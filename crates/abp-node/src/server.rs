use crate::{
    protocol::{read_frame, write_frame},
    socks5_udp,
    stats::SessionStats,
    token_digest, MAX_TOKEN_LEN, MIN_TOKEN_LEN,
};
use abp_wire::{Frame, MessageType};
use anyhow::{bail, Context, Result};
use std::{
    collections::HashSet,
    net::SocketAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};
use subtle::ConstantTimeEq;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{lookup_host, TcpListener, TcpStream, UdpSocket},
    sync::Semaphore,
    task::JoinSet,
    time::timeout,
};
use tokio_rustls::{rustls::ServerConfig, server::TlsAcceptor};
use zeroize::{Zeroize, Zeroizing};

const TLS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const FRAME_TIMEOUT: Duration = Duration::from_secs(300);
const TARGET_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const RELAY_CHUNK_SIZE: usize = 16 * 1024;
const SHUTDOWN_DRAIN_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn run(
    listener: TcpListener,
    tls_config: Arc<ServerConfig>,
    expected_token_hash: Zeroizing<[u8; 32]>,
    allowed_targets: HashSet<SocketAddr>,
    max_connections: usize,
    stats: Arc<SessionStats>,
) -> Result<()> {
    run_with_tokens(
        listener,
        tls_config,
        vec![expected_token_hash],
        allowed_targets,
        max_connections,
        stats,
    )
    .await
}

/// Runs the server with a bounded set of active bearer-token digests.
/// Removing a token from configuration and restarting the process revokes it.
pub async fn run_with_tokens(
    listener: TcpListener,
    tls_config: Arc<ServerConfig>,
    expected_token_hashes: Vec<Zeroizing<[u8; 32]>>,
    allowed_targets: HashSet<SocketAddr>,
    max_connections: usize,
    stats: Arc<SessionStats>,
) -> Result<()> {
    if max_connections == 0 {
        bail!("max_connections must be at least 1");
    }
    if expected_token_hashes.is_empty() || expected_token_hashes.len() > 256 {
        bail!("the server requires between 1 and 256 active credentials");
    }
    let acceptor = Arc::new(TlsAcceptor::from(tls_config));
    let token_hashes = Arc::new(expected_token_hashes);
    let allowed_targets = Arc::new(allowed_targets);
    let permits = Arc::new(Semaphore::new(max_connections));
    let mut connection_tasks = JoinSet::new();
    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            signal = &mut shutdown => {
                signal.context("waiting for shutdown signal")?;
                eprintln!("shutdown requested; stopping listener");
                break;
            }
            Some(joined) = connection_tasks.join_next(), if !connection_tasks.is_empty() => {
                if let Err(error) = joined {
                    eprintln!("ABP connection task failed: {error}");
                }
            }
            accepted = listener.accept() => {
                let (socket, peer) = accepted.context("accepting TCP connection")?;
                let permit = match permits.clone().try_acquire_owned() {
                    Ok(permit) => permit,
                    Err(_) => {
                        stats.rejected_limit.fetch_add(1, Ordering::Relaxed);
                        eprintln!("connection limit reached; rejected {peer}");
                        drop(socket);
                        continue;
                    }
                };
                let acceptor = acceptor.clone();
                let token_hashes = token_hashes.clone();
                let allowed_targets = allowed_targets.clone();
                let stats = stats.clone();
                connection_tasks.spawn(async move {
                    stats.accepted.fetch_add(1, Ordering::Relaxed);
                    if let Err(error) =
                        serve_connection_with_tokens(socket, acceptor, token_hashes, allowed_targets, stats).await
                    {
                        eprintln!("ABP connection from {peer} closed: {error:#}");
                    }
                    drop(permit);
                });
            }
        }
    }

    if !connection_tasks.is_empty() {
        let drain = async {
            while let Some(joined) = connection_tasks.join_next().await {
                if let Err(error) = joined {
                    eprintln!("ABP connection task failed during shutdown: {error}");
                }
            }
        };
        if timeout(SHUTDOWN_DRAIN_TIMEOUT, drain).await.is_err() {
            eprintln!("graceful shutdown deadline reached; aborting remaining ABP sessions");
            connection_tasks.abort_all();
            while connection_tasks.join_next().await.is_some() {}
        }
    }
    Ok(())
}

pub async fn serve_connection(
    socket: TcpStream,
    acceptor: Arc<TlsAcceptor>,
    expected_token_hash: Arc<Zeroizing<[u8; 32]>>,
    allowed_targets: Arc<HashSet<SocketAddr>>,
    stats: Arc<SessionStats>,
) -> Result<()> {
    serve_connection_with_tokens(
        socket,
        acceptor,
        Arc::new(vec![Zeroizing::new(**expected_token_hash)]),
        allowed_targets,
        stats,
    )
    .await
}

/// Serves one connection using every configured active credential digest.
pub async fn serve_connection_with_tokens(
    socket: TcpStream,
    acceptor: Arc<TlsAcceptor>,
    expected_token_hashes: Arc<Vec<Zeroizing<[u8; 32]>>>,
    allowed_targets: Arc<HashSet<SocketAddr>>,
    stats: Arc<SessionStats>,
) -> Result<()> {
    let mut stream = timeout(TLS_HANDSHAKE_TIMEOUT, acceptor.accept(socket))
        .await
        .context("TLS handshake timed out")?
        .context("TLS handshake failed")?;

    let mut auth = timeout(FRAME_TIMEOUT, read_frame(&mut stream))
        .await
        .context("waiting for ABP authentication timed out")??;
    stats.record_in(auth.header.message_type, auth.payload.len());
    if auth.header.message_type != MessageType::Auth || auth.header.stream_id != 0 {
        auth.payload.zeroize();
        stats.auth_failures.fetch_add(1, Ordering::Relaxed);
        bail!("expected ABP authentication frame");
    }
    if auth.payload.len() < MIN_TOKEN_LEN || auth.payload.len() > MAX_TOKEN_LEN {
        auth.payload.zeroize();
        stats.auth_failures.fetch_add(1, Ordering::Relaxed);
        send_error(&mut stream, b"authentication failed", &stats).await?;
        bail!("authentication failed");
    }

    let presented_result = token_digest(&auth.payload);
    auth.payload.zeroize();
    let presented = presented_result.context("validating bearer token")?;
    let authenticated = token_is_authorized(&presented, &expected_token_hashes);
    if !authenticated {
        stats.auth_failures.fetch_add(1, Ordering::Relaxed);
        send_error(&mut stream, b"authentication failed", &stats).await?;
        bail!("authentication failed");
    }
    stats.authenticated.fetch_add(1, Ordering::Relaxed);
    let session_stats = Arc::clone(&stats);
    let _active = ActiveSession::enter(&session_stats);

    send_frame(
        &mut stream,
        &Frame::new(MessageType::AuthOk, 0, b"ABP/1".to_vec())?,
        &stats,
    )
    .await?;

    loop {
        let frame = timeout(FRAME_TIMEOUT, read_frame(&mut stream))
            .await
            .context("ABP connection idle timeout")??;
        stats.record_in(frame.header.message_type, frame.payload.len());
        if frame.header.stream_id != 0 {
            send_error(&mut stream, b"unsupported stream id", &stats).await?;
            bail!("non-zero stream id is not supported by this alpha");
        }
        match frame.header.message_type {
            MessageType::Open => {
                if frame.payload.as_slice() == b"UDP/1" {
                    send_frame(
                        &mut stream,
                        &Frame::new(MessageType::OpenOk, 0, b"UDP/1".to_vec())?,
                        &stats,
                    )
                    .await?;
                    return relay_udp(stream, allowed_targets, stats).await;
                }

                let target_text =
                    std::str::from_utf8(&frame.payload).context("ABP Open target must be UTF-8")?;
                let target: SocketAddr = target_text
                    .parse()
                    .context("ABP Open target must be a literal IP socket address")?;
                if !allowed_targets.contains(&target) {
                    send_error(&mut stream, b"target not allowed", &stats).await?;
                    bail!("requested target is not in the server allowlist");
                }

                let upstream = match timeout(TARGET_CONNECT_TIMEOUT, TcpStream::connect(target))
                    .await
                    .context("connecting to allowed target timed out")?
                {
                    Ok(socket) => socket,
                    Err(error) => {
                        send_error(&mut stream, b"target unavailable", &stats).await?;
                        return Err(error).context("connecting to allowed target");
                    }
                };
                upstream
                    .set_nodelay(true)
                    .context("setting upstream TCP_NODELAY")?;
                send_frame(
                    &mut stream,
                    &Frame::new(MessageType::OpenOk, 0, Vec::new())?,
                    &stats,
                )
                .await?;
                return relay(stream, upstream, stats).await;
            }
            MessageType::Data => {
                send_frame(
                    &mut stream,
                    &Frame::new(MessageType::Data, 0, frame.payload)?,
                    &stats,
                )
                .await?;
            }
            MessageType::Ping => {
                send_frame(
                    &mut stream,
                    &Frame::new(MessageType::Pong, 0, frame.payload)?,
                    &stats,
                )
                .await?;
            }
            MessageType::Pong => {}
            MessageType::Close => {
                send_frame(
                    &mut stream,
                    &Frame::new(MessageType::Close, 0, Vec::new())?,
                    &stats,
                )
                .await?;
                break;
            }
            _ => {
                send_error(&mut stream, b"unexpected message type", &stats).await?;
                bail!("unexpected message type");
            }
        }
    }
    Ok(())
}

/// Relays SOCKS5 UDP datagrams inside the authenticated TLS connection.
/// Every resolved target must be an exact IP:port entry in the server allowlist.
async fn relay_udp<T>(
    tls: T,
    allowed_targets: Arc<HashSet<SocketAddr>>,
    stats: Arc<SessionStats>,
) -> Result<()>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let udp_v4 = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("binding ABP IPv4 UDP egress socket")?;
    let udp_v6 = if allowed_targets.iter().any(SocketAddr::is_ipv6) {
        Some(
            UdpSocket::bind("[::]:0")
                .await
                .context("binding ABP IPv6 UDP egress socket required by the allowlist")?,
        )
    } else {
        None
    };
    let (mut tls_reader, mut tls_writer) = tokio::io::split(tls);
    let mut ipv4_buffer = vec![0u8; 65_535];
    let mut ipv6_buffer = vec![0u8; 65_535];

    loop {
        tokio::select! {
            frame_result = timeout(FRAME_TIMEOUT, read_frame(&mut tls_reader)) => {
                let frame = frame_result
                    .context("waiting for SOCKS5 UDP request timed out")??;
                stats.record_in(frame.header.message_type, frame.payload.len());
                if frame.header.stream_id != 0 {
                    bail!("non-zero stream ID in SOCKS5 UDP association");
                }
                match frame.header.message_type {
                    MessageType::Data => {
                        let datagram = socks5_udp::parse_datagram(&frame.payload)
                            .context("invalid SOCKS5 UDP request datagram")?;
                        let target = resolve_allowed_udp_target(
                            &datagram.host,
                            datagram.port,
                            &allowed_targets,
                        )
                        .await?;
                        let sent = match target {
                            SocketAddr::V4(_) => udp_v4
                                .send_to(datagram.payload, target)
                                .await
                                .context("sending allowlisted IPv4 UDP datagram")?,
                            SocketAddr::V6(_) => udp_v6
                                .as_ref()
                                .context("IPv6 UDP egress socket is unavailable")?
                                .send_to(datagram.payload, target)
                                .await
                                .context("sending allowlisted IPv6 UDP datagram")?,
                        };
                        if sent != datagram.payload.len() {
                            bail!("short UDP datagram send");
                        }
                    }
                    MessageType::Ping => {
                        send_frame(
                            &mut tls_writer,
                            &Frame::new(MessageType::Pong, 0, frame.payload)?,
                        &stats).await?;
                    }
                    MessageType::Close => {
                        send_frame(
                            &mut tls_writer,
                            &Frame::new(MessageType::Close, 0, Vec::new())?,
                        &stats).await?;
                        return Ok(());
                    }
                    MessageType::Error => bail!("client terminated SOCKS5 UDP association"),
                    _ => bail!("unexpected ABP message in SOCKS5 UDP association"),
                }
            }
            received = timeout(FRAME_TIMEOUT, udp_v4.recv_from(&mut ipv4_buffer)) => {
                let (length, source) = received
                    .context("waiting for upstream IPv4 UDP datagram timed out")??;
                if !allowed_targets.contains(&source) {
                    continue;
                }
                let response = match socks5_udp::encode_datagram(source, &ipv4_buffer[..length]) {
                    Ok(packet) => packet,
                    Err(_) => continue,
                };
                send_frame(
                    &mut tls_writer,
                    &Frame::new(MessageType::Data, 0, response)?,
                &stats).await?;
            }
            received = async {
                match udp_v6.as_ref() {
                    Some(socket) => timeout(FRAME_TIMEOUT, socket.recv_from(&mut ipv6_buffer)).await,
                    None => std::future::pending().await,
                }
            }, if udp_v6.is_some() => {
                let (length, source) = received
                    .context("waiting for upstream IPv6 UDP datagram timed out")??;
                if !allowed_targets.contains(&source) {
                    continue;
                }
                let response = match socks5_udp::encode_datagram(source, &ipv6_buffer[..length]) {
                    Ok(packet) => packet,
                    Err(_) => continue,
                };
                send_frame(
                    &mut tls_writer,
                    &Frame::new(MessageType::Data, 0, response)?,
                &stats).await?;
            }
        }
    }
}

async fn resolve_allowed_udp_target(
    host: &str,
    port: u16,
    allowed_targets: &HashSet<SocketAddr>,
) -> Result<SocketAddr> {
    if let Ok(address) = host.parse::<std::net::IpAddr>() {
        let target = SocketAddr::new(address, port);
        if allowed_targets.contains(&target) {
            return Ok(target);
        }
        bail!("requested UDP target is not in the server allowlist");
    }

    let mut addresses = timeout(Duration::from_secs(10), lookup_host((host, port)))
        .await
        .context("resolving SOCKS5 UDP destination timed out")?
        .context("resolving SOCKS5 UDP destination")?;

    addresses
        .find(|address| allowed_targets.contains(address))
        .ok_or_else(|| anyhow::anyhow!("no resolved UDP destination is in the server allowlist"))
}

async fn relay<T>(tls: T, upstream: TcpStream, stats: Arc<SessionStats>) -> Result<()>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let (mut tls_reader, mut tls_writer) = tokio::io::split(tls);
    let (mut upstream_reader, mut upstream_writer) = tokio::io::split(upstream);
    let mut buffer = [0u8; RELAY_CHUNK_SIZE];
    let mut client_closed = false;
    let mut upstream_closed = false;

    loop {
        if client_closed && upstream_closed {
            break;
        }
        tokio::select! {
            read_result = timeout(FRAME_TIMEOUT, upstream_reader.read(&mut buffer)), if !upstream_closed => {
                let count = read_result.context("upstream read timed out")??;
                if count == 0 {
                    send_frame(
                        &mut tls_writer,
                        &Frame::new(MessageType::Close, 0, Vec::new())?,
                    &stats).await?;
                    upstream_closed = true;
                    continue;
                }
                let payload = buffer[..count].to_vec();
                send_frame(
                    &mut tls_writer,
                    &Frame::new(MessageType::Data, 0, payload)?,
                &stats).await?;
            }
            frame_result = timeout(FRAME_TIMEOUT, read_frame(&mut tls_reader)), if !client_closed => {
                let frame = frame_result.context("waiting for client data timed out")??;
                stats.record_in(frame.header.message_type, frame.payload.len());
                if frame.header.stream_id != 0 {
                    send_frame(
                        &mut tls_writer,
                        &Frame::new(MessageType::Error, 0, b"unsupported stream id".to_vec())?,
                    &stats).await?;
                    bail!("non-zero stream ID in relay");
                }
                match frame.header.message_type {
                    MessageType::Data => {
                        timeout(FRAME_TIMEOUT, upstream_writer.write_all(&frame.payload))
                            .await
                            .context("upstream write timed out")??;
                    }
                    MessageType::Ping => {
                        send_frame(
                            &mut tls_writer,
                            &Frame::new(MessageType::Pong, 0, frame.payload)?,
                        &stats).await?;
                    }
                    MessageType::Close => {
                        upstream_writer.shutdown().await.context("half-closing upstream")?;
                        client_closed = true;
                    }
                    _ => bail!("unexpected message type during TCP relay"),
                }
            }
        }
    }
    Ok(())
}

async fn send_error<S>(stream: &mut S, message: &[u8], stats: &SessionStats) -> Result<()>
where
    S: tokio::io::AsyncWrite + Unpin,
{
    send_frame(
        stream,
        &Frame::new(MessageType::Error, 0, message.to_vec())?,
        stats,
    )
    .await
}

async fn send_frame<S>(stream: &mut S, frame: &Frame, stats: &SessionStats) -> Result<()>
where
    S: tokio::io::AsyncWrite + Unpin,
{
    timeout(FRAME_TIMEOUT, write_frame(stream, frame))
        .await
        .context("writing ABP frame timed out")??;
    stats.record_out(frame.header.message_type, frame.payload.len());
    Ok(())
}

fn token_is_authorized(presented: &[u8; 32], expected: &[Zeroizing<[u8; 32]>]) -> bool {
    // Always compare every configured digest so the matching token's index
    // cannot be inferred from an early return.
    let mut matched = 0u8;
    for digest in expected {
        matched |= u8::from(bool::from(digest[..].ct_eq(&presented[..])));
    }
    matched != 0
}

struct ActiveSession<'a> {
    active: &'a AtomicU64,
}

impl<'a> ActiveSession<'a> {
    fn enter(stats: &'a SessionStats) -> Self {
        stats.active.fetch_add(1, Ordering::Relaxed);
        Self {
            active: &stats.active,
        }
    }
}

impl Drop for ActiveSession<'_> {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod credential_tests {
    use super::*;
    use crate::token_digest;

    #[test]
    fn checks_all_active_credentials_and_supports_rotation() {
        let first = b"first-active-token-with-at-least-32-bytes";
        let second = b"second-active-token-with-at-least-32-bytes";
        let revoked = b"revoked-token-with-at-least-32-bytes";
        let active = vec![token_digest(first).unwrap(), token_digest(second).unwrap()];

        assert!(token_is_authorized(&token_digest(first).unwrap(), &active));
        assert!(token_is_authorized(&token_digest(second).unwrap(), &active));
        assert!(!token_is_authorized(
            &token_digest(revoked).unwrap(),
            &active
        ));

        // Rotation and revocation take effect when the active set is replaced
        // on restart; no runtime management endpoint is exposed.
        let rotated = vec![token_digest(second).unwrap()];
        assert!(token_is_authorized(
            &token_digest(second).unwrap(),
            &rotated
        ));
        assert!(!token_is_authorized(
            &token_digest(first).unwrap(),
            &rotated
        ));
    }

    #[test]
    fn rejects_an_empty_active_credential_set() {
        assert!(!token_is_authorized(&[0u8; 32], &[]));
    }
}
