use crate::{
    protocol::{read_frame, write_frame},
    tls::server_name,
    token_digest,
};
use abp_wire::{Frame, MessageType};
use anyhow::{bail, Context, Result};
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{lookup_host, TcpStream, UdpSocket},
    time::timeout,
};
use tokio_rustls::{client::TlsStream, rustls::ClientConfig, TlsConnector};
use zeroize::{Zeroize, Zeroizing};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const OPERATION_TIMEOUT: Duration = Duration::from_secs(30);
const STREAM_TIMEOUT: Duration = Duration::from_secs(300);
const SOCKS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const RELAY_CHUNK_SIZE: usize = 16 * 1024;

async fn connect_authenticated(
    address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: &[u8],
) -> Result<TlsStream<TcpStream>> {
    let _ = token_digest(token).context("validating token length")?;
    let socket = timeout(CONNECT_TIMEOUT, TcpStream::connect(address))
        .await
        .context("TCP connection timed out")?
        .context("connecting to ABP server")?;
    socket.set_nodelay(true).context("enabling TCP_NODELAY")?;

    let connector = TlsConnector::from(config);
    let server_name = server_name(server_name_text)?;
    let mut stream = timeout(OPERATION_TIMEOUT, connector.connect(server_name, socket))
        .await
        .context("TLS 1.3 handshake timed out")?
        .context("TLS server certificate verification or handshake failed")?;

    let mut auth = Frame::new(MessageType::Auth, 0, token.to_vec())?;
    let auth_result = send_limited(&mut stream, &auth).await;
    auth.payload.zeroize();
    auth_result?;

    let response = read_limited(&mut stream).await?;
    match response.header.message_type {
        MessageType::AuthOk
            if response.header.stream_id == 0 && response.payload.as_slice() == b"ABP/1" =>
        {
            Ok(stream)
        }
        MessageType::Error if response.header.stream_id == 0 => {
            bail!("ABP server rejected authentication")
        }
        _ => bail!("unexpected or malformed response to ABP authentication"),
    }
}

async fn open_forward_stream(
    server_address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: &[u8],
    remote_target: SocketAddr,
) -> Result<TlsStream<TcpStream>> {
    let mut tls = connect_authenticated(server_address, server_name_text, config, token).await?;
    let target_text = remote_target.to_string().into_bytes();
    send_limited(&mut tls, &Frame::new(MessageType::Open, 0, target_text)?).await?;
    let open_response = read_limited(&mut tls).await?;
    match open_response.header.message_type {
        MessageType::OpenOk
            if open_response.header.stream_id == 0 && open_response.payload.is_empty() =>
        {
            Ok(tls)
        }
        MessageType::Error if open_response.header.stream_id == 0 => {
            bail!("ABP server denied the target or could not connect")
        }
        _ => bail!("unexpected or malformed response to ABP Open"),
    }
}

pub async fn exchange(
    address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: &[u8],
    message: &[u8],
) -> Result<Vec<u8>> {
    if message.len() > abp_wire::DEFAULT_MAX_PAYLOAD {
        bail!("message exceeds the ABP 1 MiB frame limit");
    }
    let mut stream = connect_authenticated(address, server_name_text, config, token).await?;

    send_limited(
        &mut stream,
        &Frame::new(MessageType::Data, 0, message.to_vec())?,
    )
    .await?;
    let response = read_limited(&mut stream).await?;
    if response.header.message_type != MessageType::Data || response.header.stream_id != 0 {
        bail!("ABP server returned an unexpected data response");
    }

    send_limited(&mut stream, &Frame::new(MessageType::Close, 0, Vec::new())?).await?;
    let close_response = read_limited(&mut stream).await?;
    if close_response.header.message_type != MessageType::Close
        || close_response.header.stream_id != 0
        || !close_response.payload.is_empty()
    {
        bail!("ABP server returned an invalid close acknowledgement");
    }
    Ok(response.payload)
}

/// Relays one local TCP connection through ABP to an explicitly authorized
/// literal IP:port target. The server controls the target allowlist.
pub async fn forward_socket(
    local: TcpStream,
    server_address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: Arc<Zeroizing<String>>,
    remote_target: SocketAddr,
) -> Result<()> {
    let tls = open_forward_stream(
        server_address,
        server_name_text,
        config,
        token.as_bytes(),
        remote_target,
    )
    .await?;
    relay_stream(local, tls).await
}

/// Handles one local SOCKS5 session. CONNECT uses an ABP TCP stream;
/// UDP ASSOCIATE carries complete SOCKS5 UDP datagrams inside the same TLS 1.3
/// connection. Keep this listener bound to loopback.
pub async fn socks5_forward_socket(
    mut local: TcpStream,
    server_address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: Arc<Zeroizing<String>>,
) -> Result<()> {
    local
        .set_nodelay(true)
        .context("enabling local TCP_NODELAY")?;

    match read_socks5_request(&mut local).await? {
        Socks5Command::Connect(remote_target) => {
            let tls = match open_forward_stream(
                server_address,
                server_name_text,
                config,
                token.as_bytes(),
                remote_target,
            )
            .await
            {
                Ok(tls) => tls,
                Err(error) => {
                    let _ = send_socks5_reply(&mut local, 0x01).await;
                    return Err(error);
                }
            };

            send_socks5_reply(&mut local, 0x00).await?;
            relay_stream(local, tls).await
        }
        Socks5Command::UdpAssociate => {
            socks5_udp_associate(local, server_address, server_name_text, config, token).await
        }
    }
}

enum Socks5Command {
    Connect(SocketAddr),
    UdpAssociate,
}

async fn read_socks5_request(local: &mut TcpStream) -> Result<Socks5Command> {
    let mut greeting = [0u8; 2];
    read_local_exact(local, &mut greeting).await?;
    if greeting[0] != 5 || greeting[1] == 0 {
        send_socks5_method_reply(local, 0xff).await?;
        bail!("invalid SOCKS5 greeting");
    }

    let mut methods = vec![0u8; greeting[1] as usize];
    read_local_exact(local, &mut methods).await?;
    if !methods.contains(&0x00) {
        send_socks5_method_reply(local, 0xff).await?;
        bail!("SOCKS5 client does not offer no-authentication mode");
    }
    send_socks5_method_reply(local, 0x00).await?;

    let mut request = [0u8; 4];
    read_local_exact(local, &mut request).await?;
    if request[0] != 5 || request[2] != 0 {
        send_socks5_reply(local, 0x01).await?;
        bail!("invalid SOCKS5 request header");
    }
    if request[1] != 0x01 && request[1] != 0x03 {
        send_socks5_reply(local, 0x07).await?;
        bail!("only SOCKS5 CONNECT and UDP ASSOCIATE are supported");
    }
    let is_udp = request[1] == 0x03;

    let (host, port) = match request[3] {
        0x01 => {
            let mut address = [0u8; 4];
            read_local_exact(local, &mut address).await?;
            let port = read_socks5_port(local).await?;
            (Ipv4Addr::from(address).to_string(), port)
        }
        0x04 => {
            let mut address = [0u8; 16];
            read_local_exact(local, &mut address).await?;
            let port = read_socks5_port(local).await?;
            (Ipv6Addr::from(address).to_string(), port)
        }
        0x03 => {
            let mut length = [0u8; 1];
            read_local_exact(local, &mut length).await?;
            if length[0] == 0 || length[0] > 253 {
                send_socks5_reply(local, 0x08).await?;
                bail!("invalid SOCKS5 domain-name length");
            }
            let mut domain_bytes = vec![0u8; length[0] as usize];
            read_local_exact(local, &mut domain_bytes).await?;
            let domain = match std::str::from_utf8(&domain_bytes) {
                Ok(domain) if !domain.is_empty() => domain.to_owned(),
                Ok(_) => {
                    send_socks5_reply(local, 0x04).await?;
                    bail!("SOCKS5 domain name is empty");
                }
                Err(error) => {
                    send_socks5_reply(local, 0x04).await?;
                    return Err(error).context("SOCKS5 domain name is not valid UTF-8");
                }
            };
            let port = read_socks5_port(local).await?;
            (domain, port)
        }
        _ => {
            send_socks5_reply(local, 0x08).await?;
            bail!("unsupported SOCKS5 address type");
        }
    };

    if is_udp {
        return Ok(Socks5Command::UdpAssociate);
    }
    if port == 0 {
        send_socks5_reply(local, 0x08).await?;
        bail!("SOCKS5 destination port must be non-zero");
    }

    if let Ok(address) = host.parse::<IpAddr>() {
        return Ok(Socks5Command::Connect(SocketAddr::new(address, port)));
    }
    let mut addresses =
        match timeout(SOCKS_HANDSHAKE_TIMEOUT, lookup_host((host.as_str(), port))).await {
            Ok(Ok(addresses)) => addresses,
            Ok(Err(error)) => {
                send_socks5_reply(local, 0x04).await?;
                return Err(error).context("resolving SOCKS5 destination");
            }
            Err(_) => {
                send_socks5_reply(local, 0x04).await?;
                bail!("resolving SOCKS5 destination timed out");
            }
        };
    match addresses.next() {
        Some(address) => Ok(Socks5Command::Connect(address)),
        None => {
            send_socks5_reply(local, 0x04).await?;
            bail!("SOCKS5 destination could not be resolved");
        }
    }
}

/// Backwards-compatible CONNECT-only parser used by the parser unit tests.
#[cfg(test)]
async fn read_socks5_target(local: &mut TcpStream) -> Result<SocketAddr> {
    match read_socks5_request(local).await? {
        Socks5Command::Connect(target) => Ok(target),
        Socks5Command::UdpAssociate => bail!("SOCKS5 request is UDP ASSOCIATE, not CONNECT"),
    }
}

async fn socks5_udp_associate(
    mut local: TcpStream,
    server_address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: Arc<Zeroizing<String>>,
) -> Result<()> {
    let local_ip = local.local_addr()?.ip();
    let client_ip = local.peer_addr()?.ip();
    let udp = UdpSocket::bind(SocketAddr::new(local_ip, 0))
        .await
        .context("binding local SOCKS5 UDP relay")?;

    let mut tls =
        connect_authenticated(server_address, server_name_text, config, token.as_bytes()).await?;
    send_limited(
        &mut tls,
        &Frame::new(MessageType::Open, 0, b"UDP/1".to_vec())?,
    )
    .await?;
    let response = read_limited(&mut tls).await?;
    if response.header.message_type != MessageType::OpenOk
        || response.header.stream_id != 0
        || response.payload.as_slice() != b"UDP/1"
    {
        bail!("ABP server did not accept SOCKS5 UDP association");
    }

    send_socks5_bound_reply(&mut local, udp.local_addr()?).await?;
    let (mut control_reader, _control_writer) = tokio::io::split(local);
    let (mut tls_reader, mut tls_writer) = tokio::io::split(tls);
    let mut udp_buffer = vec![0u8; 65_535];
    let mut control_buffer = [0u8; 256];
    let mut client_endpoint: Option<SocketAddr> = None;

    loop {
        tokio::select! {
            received = udp.recv_from(&mut udp_buffer) => {
                let (length, source) = received.context("receiving local SOCKS5 UDP datagram")?;
                if source.ip() != client_ip {
                    continue;
                }
                let packet = &udp_buffer[..length];
                if crate::socks5_udp::parse_datagram(packet).is_err() {
                    continue;
                }
                match client_endpoint {
                    Some(endpoint) if endpoint != source => continue,
                    Some(_) => {}
                    None => client_endpoint = Some(source),
                }
                send_limited(
                    &mut tls_writer,
                    &Frame::new(MessageType::Data, 0, packet.to_vec())?,
                ).await?;
            }
            frame_result = timeout(STREAM_TIMEOUT, read_frame(&mut tls_reader)) => {
                let frame = frame_result.context("waiting for upstream SOCKS5 UDP response timed out")??;
                if frame.header.stream_id != 0 {
                    bail!("non-zero stream ID in SOCKS5 UDP association");
                }
                match frame.header.message_type {
                    MessageType::Data => {
                        if let Some(endpoint) = client_endpoint {
                            udp.send_to(&frame.payload, endpoint)
                                .await
                                .context("sending SOCKS5 UDP response to local application")?;
                        }
                    }
                    MessageType::Ping => {
                        send_limited(
                            &mut tls_writer,
                            &Frame::new(MessageType::Pong, 0, frame.payload)?,
                        ).await?;
                    }
                    MessageType::Close => {
                        send_limited(
                            &mut tls_writer,
                            &Frame::new(MessageType::Close, 0, Vec::new())?,
                        ).await?;
                        return Ok(());
                    }
                    MessageType::Error => bail!("ABP server terminated SOCKS5 UDP association"),
                    _ => bail!("unexpected ABP message in SOCKS5 UDP association"),
                }
            }
            control_result = timeout(STREAM_TIMEOUT, control_reader.read(&mut control_buffer)) => {
                match control_result {
                    Ok(Ok(0)) => {
                        send_limited(
                            &mut tls_writer,
                            &Frame::new(MessageType::Close, 0, Vec::new())?,
                        ).await?;
                        return Ok(());
                    }
                    Ok(Ok(_)) => {}
                    Ok(Err(error)) => return Err(error).context("reading SOCKS5 control connection"),
                    Err(_) => bail!("SOCKS5 UDP control connection timed out"),
                }
            }
        }
    }
}

async fn send_socks5_bound_reply(local: &mut TcpStream, address: SocketAddr) -> Result<()> {
    let mut response = vec![5, 0, 0];
    match address {
        SocketAddr::V4(address) => {
            response.push(0x01);
            response.extend_from_slice(&address.ip().octets());
            response.extend_from_slice(&address.port().to_be_bytes());
        }
        SocketAddr::V6(address) => {
            response.push(0x04);
            response.extend_from_slice(&address.ip().octets());
            response.extend_from_slice(&address.port().to_be_bytes());
        }
    }
    timeout(SOCKS_HANDSHAKE_TIMEOUT, local.write_all(&response))
        .await
        .context("writing SOCKS5 UDP relay address timed out")?
        .context("writing SOCKS5 UDP relay address")
}

async fn read_socks5_port(local: &mut TcpStream) -> Result<u16> {
    let mut bytes = [0u8; 2];
    read_local_exact(local, &mut bytes).await?;
    Ok(u16::from_be_bytes(bytes))
}

async fn read_local_exact(local: &mut TcpStream, buffer: &mut [u8]) -> Result<()> {
    timeout(SOCKS_HANDSHAKE_TIMEOUT, local.read_exact(buffer))
        .await
        .context("SOCKS5 handshake timed out")?
        .context("reading SOCKS5 handshake")?;
    Ok(())
}

async fn send_socks5_method_reply(local: &mut TcpStream, method: u8) -> Result<()> {
    timeout(SOCKS_HANDSHAKE_TIMEOUT, local.write_all(&[5, method]))
        .await
        .context("writing SOCKS5 method reply timed out")?
        .context("writing SOCKS5 method reply")
}

async fn send_socks5_reply(local: &mut TcpStream, reply: u8) -> Result<()> {
    let response = [5, reply, 0, 1, 0, 0, 0, 0, 0, 0];
    timeout(SOCKS_HANDSHAKE_TIMEOUT, local.write_all(&response))
        .await
        .context("writing SOCKS5 connection reply timed out")?
        .context("writing SOCKS5 connection reply")
}

async fn relay_stream(local: TcpStream, tls: TlsStream<TcpStream>) -> Result<()> {
    local
        .set_nodelay(true)
        .context("enabling local TCP_NODELAY")?;
    let (mut local_reader, mut local_writer) = tokio::io::split(local);
    let (mut tls_reader, mut tls_writer) = tokio::io::split(tls);
    let mut buffer = [0u8; RELAY_CHUNK_SIZE];
    let mut local_closed = false;
    let mut remote_closed = false;

    loop {
        if local_closed && remote_closed {
            break;
        }
        tokio::select! {
            local_result = timeout(STREAM_TIMEOUT, local_reader.read(&mut buffer)), if !local_closed => {
                let count = local_result.context("local TCP read timed out")??;
                if count == 0 {
                    send_limited(
                        &mut tls_writer,
                        &Frame::new(MessageType::Close, 0, Vec::new())?,
                    ).await?;
                    local_closed = true;
                } else {
                    let payload = buffer[..count].to_vec();
                    send_limited(
                        &mut tls_writer,
                        &Frame::new(MessageType::Data, 0, payload)?,
                    ).await?;
                }
            }
            frame_result = timeout(STREAM_TIMEOUT, read_frame(&mut tls_reader)), if !remote_closed => {
                let frame = frame_result.context("waiting for remote TCP data timed out")??;
                if frame.header.stream_id != 0 {
                    bail!("non-zero stream ID in forwarded connection");
                }
                match frame.header.message_type {
                    MessageType::Data => {
                        timeout(STREAM_TIMEOUT, local_writer.write_all(&frame.payload))
                            .await
                            .context("writing to local TCP client timed out")??;
                    }
                    MessageType::Ping => {
                        send_limited(
                            &mut tls_writer,
                            &Frame::new(MessageType::Pong, 0, frame.payload)?,
                        ).await?;
                    }
                    MessageType::Close => {
                        local_writer.shutdown().await.context("closing local TCP write half")?;
                        remote_closed = true;
                    }
                    MessageType::Error => bail!("ABP server terminated the forwarded connection"),
                    _ => bail!("unexpected ABP message in forwarded connection"),
                }
            }
        }
    }
    Ok(())
}

async fn send_limited<S>(stream: &mut S, frame: &Frame) -> Result<()>
where
    S: tokio::io::AsyncWrite + Unpin,
{
    timeout(STREAM_TIMEOUT, write_frame(stream, frame))
        .await
        .context("writing ABP frame timed out")?
}

async fn read_limited<S>(stream: &mut S) -> Result<Frame>
where
    S: tokio::io::AsyncRead + Unpin,
{
    timeout(OPERATION_TIMEOUT, read_frame(stream))
        .await
        .context("reading ABP frame timed out")?
}

#[cfg(test)]
mod socks5_tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn rejects_clients_that_do_not_offer_no_authentication() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_socks5_target(&mut socket).await
        });

        let mut client = TcpStream::connect(address).await.unwrap();
        client.write_all(&[5, 1, 2]).await.unwrap();
        let mut reply = [0u8; 2];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(reply, [5, 0xff]);
        assert!(server.await.unwrap().is_err());
    }

    #[tokio::test]
    async fn invalid_utf8_domain_gets_a_socks5_host_unreachable_reply() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let result = read_socks5_target(&mut socket).await;
            socket.shutdown().await.unwrap();
            result
        });

        let mut client = TcpStream::connect(address).await.unwrap();
        client.write_all(&[5, 1, 0]).await.unwrap();
        let mut method_reply = [0u8; 2];
        client.read_exact(&mut method_reply).await.unwrap();
        assert_eq!(method_reply, [5, 0]);

        client
            .write_all(&[5, 1, 0, 3, 1, 0xff, 0, 80])
            .await
            .unwrap();
        let mut reply = [0u8; 10];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(reply[0], 5);
        assert_eq!(reply[1], 0x04);
        assert!(server.await.unwrap().is_err());
    }

    #[tokio::test]
    async fn rejects_zero_destination_port_with_address_error() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_socks5_target(&mut socket).await
        });

        let mut client = TcpStream::connect(address).await.unwrap();
        client.write_all(&[5, 1, 0]).await.unwrap();
        let mut method_reply = [0u8; 2];
        client.read_exact(&mut method_reply).await.unwrap();
        assert_eq!(method_reply, [5, 0]);

        client
            .write_all(&[5, 1, 0, 1, 127, 0, 0, 1, 0, 0])
            .await
            .unwrap();
        let mut reply = [0u8; 10];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(reply[1], 0x08);
        assert!(server.await.unwrap().is_err());
    }
}
