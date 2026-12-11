use crate::{
    protocol::{read_frame, write_frame},
    tls::server_name,
    token_digest,
};
use abp_wire::{Frame, MessageType};
use anyhow::{bail, Context, Result};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};
use tokio_rustls::{client::TlsStream, rustls::ClientConfig, TlsConnector};
use zeroize::{Zeroize, Zeroizing};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const OPERATION_TIMEOUT: Duration = Duration::from_secs(30);
const STREAM_TIMEOUT: Duration = Duration::from_secs(300);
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
        MessageType::AuthOk if response.header.stream_id == 0 => Ok(stream),
        MessageType::Error => bail!("ABP server rejected authentication"),
        _ => bail!("unexpected response to ABP authentication"),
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
    if close_response.header.message_type != MessageType::Close {
        bail!("ABP server did not acknowledge close");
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
    local.set_nodelay(true).context("enabling local TCP_NODELAY")?;
    let mut tls = connect_authenticated(
        server_address,
        server_name_text,
        config,
        token.as_bytes(),
    )
    .await?;

    let target_text = remote_target.to_string().into_bytes();
    send_limited(
        &mut tls,
        &Frame::new(MessageType::Open, 0, target_text)?,
    )
    .await?;
    let open_response = read_limited(&mut tls).await?;
    match open_response.header.message_type {
        MessageType::OpenOk => {}
        MessageType::Error => bail!("ABP server denied the target or could not connect"),
        _ => bail!("unexpected response to ABP Open"),
    }

    let (mut local_reader, mut local_writer) = tokio::io::split(local);
    let (mut tls_reader, mut tls_writer) = tokio::io::split(tls);
    let mut buffer = [0u8; RELAY_CHUNK_SIZE];
    let mut local_closed = false;

    loop {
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
            frame_result = timeout(STREAM_TIMEOUT, read_frame(&mut tls_reader)) => {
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
                        break;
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
