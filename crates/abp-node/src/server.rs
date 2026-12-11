use crate::{
    protocol::{read_frame, write_frame},
    token_digest,
};
use abp_wire::{Frame, MessageType};
use anyhow::{bail, Context, Result};
use std::{sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
use tokio::{
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    time::timeout,
};
use tokio_rustls::{rustls::ServerConfig, server::TlsAcceptor};
use zeroize::{Zeroize, Zeroizing};

const MAX_CONNECTIONS: usize = 128;
const TLS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const FRAME_TIMEOUT: Duration = Duration::from_secs(300);

pub async fn run(
    listener: TcpListener,
    tls_config: Arc<ServerConfig>,
    expected_token_hash: Zeroizing<[u8; 32]>,
) -> Result<()> {
    let acceptor = Arc::new(TlsAcceptor::from(tls_config));
    let token_hash = Arc::new(expected_token_hash);
    let permits = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            signal = &mut shutdown => {
                signal.context("waiting for shutdown signal")?;
                eprintln!("shutdown requested; stopping listener");
                break;
            }
            accepted = listener.accept() => {
                let (socket, peer) = accepted.context("accepting TCP connection")?;
                let permit = match permits.clone().try_acquire_owned() {
                    Ok(permit) => permit,
                    Err(_) => {
                        eprintln!("connection limit reached; rejected {peer}");
                        drop(socket);
                        continue;
                    }
                };
                let acceptor = acceptor.clone();
                let token_hash = token_hash.clone();
                tokio::spawn(async move {
                    if let Err(error) = serve_connection(socket, acceptor, token_hash).await {
                        eprintln!("ABP connection from {peer} closed: {error:#}");
                    }
                    drop(permit);
                });
            }
        }
    }
    Ok(())
}

pub async fn serve_connection(
    socket: TcpStream,
    acceptor: Arc<TlsAcceptor>,
    expected_token_hash: Arc<Zeroizing<[u8; 32]>>,
) -> Result<()> {
    let mut stream = timeout(TLS_HANDSHAKE_TIMEOUT, acceptor.accept(socket))
        .await
        .context("TLS handshake timed out")?
        .context("TLS handshake failed")?;

    let mut auth = timeout(FRAME_TIMEOUT, read_frame(&mut stream))
        .await
        .context("waiting for ABP authentication timed out")??;
    if auth.header.message_type != MessageType::Auth || auth.header.stream_id != 0 {
        bail!("expected ABP authentication frame");
    }
    if auth.payload.is_empty() || auth.payload.len() > 512 {
        auth.payload.zeroize();
        send_error(&mut stream, b"authentication failed").await?;
        bail!("authentication failed");
    }

    let presented = token_digest(&auth.payload)?;
    auth.payload.zeroize();
    let authenticated = bool::from(expected_token_hash[..].ct_eq(&presented[..]));
    if !authenticated {
        send_error(&mut stream, b"authentication failed").await?;
        bail!("authentication failed");
    }

    send_frame(
        &mut stream,
        &Frame::new(MessageType::AuthOk, 0, b"ABP/1".to_vec())?,
    )
    .await?;

    loop {
        let frame = timeout(FRAME_TIMEOUT, read_frame(&mut stream))
            .await
            .context("ABP connection idle timeout")??;
        if frame.header.stream_id != 0 {
            send_error(&mut stream, b"unsupported stream id").await?;
            bail!("non-zero stream id is not supported by this alpha");
        }
        match frame.header.message_type {
            MessageType::Data => {
                send_frame(
                    &mut stream,
                    &Frame::new(MessageType::Data, 0, frame.payload)?,
                )
                .await?;
            }
            MessageType::Ping => {
                send_frame(
                    &mut stream,
                    &Frame::new(MessageType::Pong, 0, frame.payload)?,
                )
                .await?;
            }
            MessageType::Pong => {}
            MessageType::Close => {
                send_frame(&mut stream, &Frame::new(MessageType::Close, 0, Vec::new())?).await?;
                break;
            }
            _ => {
                send_error(&mut stream, b"unexpected message type").await?;
                bail!("unexpected message type");
            }
        }
    }
    Ok(())
}

async fn send_error<S>(stream: &mut S, message: &[u8]) -> Result<()>
where
    S: tokio::io::AsyncWrite + Unpin,
{
    send_frame(
        stream,
        &Frame::new(MessageType::Error, 0, message.to_vec())?,
    )
    .await
}

async fn send_frame<S>(stream: &mut S, frame: &Frame) -> Result<()>
where
    S: tokio::io::AsyncWrite + Unpin,
{
    timeout(FRAME_TIMEOUT, write_frame(stream, frame))
        .await
        .context("writing ABP frame timed out")?
}
