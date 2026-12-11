use crate::{
    protocol::{read_frame, write_frame},
    tls::server_name,
    token_digest,
};
use abp_wire::{Frame, MessageType};
use anyhow::{bail, Context, Result};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{net::TcpStream, time::timeout};
use tokio_rustls::{rustls::ClientConfig, TlsConnector};
use zeroize::Zeroize;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const OPERATION_TIMEOUT: Duration = Duration::from_secs(30);

pub async fn exchange(
    address: SocketAddr,
    server_name_text: &str,
    config: Arc<ClientConfig>,
    token: &[u8],
    message: &[u8],
) -> Result<Vec<u8>> {
    let _ = token_digest(token).context("validating token length")?;
    if message.len() > abp_wire::DEFAULT_MAX_PAYLOAD {
        bail!("message exceeds the ABP 1 MiB frame limit");
    }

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
    let auth_result = timeout(OPERATION_TIMEOUT, write_frame(&mut stream, &auth))
        .await
        .context("sending ABP authentication timed out")?;
    auth.payload.zeroize();
    auth_result?;

    let response = timeout(OPERATION_TIMEOUT, read_frame(&mut stream))
        .await
        .context("ABP authentication response timed out")??;
    match response.header.message_type {
        MessageType::AuthOk if response.header.stream_id == 0 => {}
        MessageType::Error => bail!("ABP server rejected authentication"),
        _ => bail!("unexpected response to ABP authentication"),
    }

    timeout(
        OPERATION_TIMEOUT,
        write_frame(
            &mut stream,
            &Frame::new(MessageType::Data, 0, message.to_vec())?,
        ),
    )
    .await
    .context("sending ABP data timed out")??;

    let response = timeout(OPERATION_TIMEOUT, read_frame(&mut stream))
        .await
        .context("waiting for ABP data response timed out")??;
    if response.header.message_type != MessageType::Data || response.header.stream_id != 0 {
        bail!("ABP server returned an unexpected data response");
    }

    timeout(
        OPERATION_TIMEOUT,
        write_frame(&mut stream, &Frame::new(MessageType::Close, 0, Vec::new())?),
    )
    .await
    .context("sending ABP close timed out")??;
    let close_response = timeout(OPERATION_TIMEOUT, read_frame(&mut stream))
        .await
        .context("waiting for ABP close acknowledgement timed out")??;
    if close_response.header.message_type != MessageType::Close {
        bail!("ABP server did not acknowledge close");
    }
    Ok(response.payload)
}
