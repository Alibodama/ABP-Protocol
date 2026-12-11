use abp_wire::{Frame, FrameError, Header, DEFAULT_MAX_PAYLOAD, HEADER_LEN};
use anyhow::{Context, Result};
use zeroize::Zeroizing;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Reads a complete ABP frame, validating its fixed header before allocating
/// memory for its payload.
pub async fn read_frame<S>(stream: &mut S) -> Result<Frame>
where
    S: AsyncRead + Unpin,
{
    let mut header_bytes = [0u8; HEADER_LEN];
    stream
        .read_exact(&mut header_bytes)
        .await
        .context("reading ABP frame header")?;

    let header = Header::decode(&header_bytes, DEFAULT_MAX_PAYLOAD)
        .context("validating ABP frame header")?;
    let total_len = HEADER_LEN
        .checked_add(header.payload_len as usize)
        .ok_or(FrameError::LengthOverflow)?;

    let mut encoded = Zeroizing::new(Vec::with_capacity(total_len));
    encoded.extend_from_slice(&header_bytes);
    encoded.resize(total_len, 0);
    stream
        .read_exact(&mut encoded[HEADER_LEN..])
        .await
        .context("reading ABP frame payload")?;

    Frame::decode(&encoded, DEFAULT_MAX_PAYLOAD).context("validating ABP frame")
}

pub async fn write_frame<S>(stream: &mut S, frame: &Frame) -> Result<()>
where
    S: AsyncWrite + Unpin,
{
    let encoded = Zeroizing::new(frame.encode().context("encoding ABP frame")?);
    stream
        .write_all(&encoded)
        .await
        .context("writing ABP frame")?;
    stream.flush().await.context("flushing ABP frame")
}
