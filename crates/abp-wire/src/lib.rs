//! ABP/0.1 fixed-header framing and strict frame validation.
//!
//! This crate deliberately does not perform I/O. Callers must apply transport
//! timeouts and resource limits before allocating based on untrusted lengths.

use thiserror::Error;

pub const MAGIC: [u8; 4] = *b"ABP1";
pub const PROTOCOL_VERSION: u8 = 1;
pub const HEADER_LEN: usize = 16;
pub const DEFAULT_MAX_PAYLOAD: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MessageType {
    ClientHello = 1,
    ServerHello = 2,
    ClientFinish = 3,
    Data = 4,
    Close = 5,
    Ping = 6,
    Pong = 7,
    Error = 8,
    Auth = 9,
    AuthOk = 10,
    Open = 11,
    OpenOk = 12,
}

impl TryFrom<u8> for MessageType {
    type Error = FrameError;

    fn try_from(value: u8) -> Result<Self, FrameError> {
        match value {
            1 => Ok(Self::ClientHello),
            2 => Ok(Self::ServerHello),
            3 => Ok(Self::ClientFinish),
            4 => Ok(Self::Data),
            5 => Ok(Self::Close),
            6 => Ok(Self::Ping),
            7 => Ok(Self::Pong),
            8 => Ok(Self::Error),
            9 => Ok(Self::Auth),
            10 => Ok(Self::AuthOk),
            11 => Ok(Self::Open),
            12 => Ok(Self::OpenOk),
            other => Err(FrameError::UnknownMessageType(other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub version: u8,
    pub message_type: MessageType,
    pub flags: u16,
    pub stream_id: u32,
    pub payload_len: u32,
}

impl Header {
    pub fn new(
        message_type: MessageType,
        stream_id: u32,
        payload_len: usize,
    ) -> Result<Self, FrameError> {
        if payload_len > DEFAULT_MAX_PAYLOAD {
            return Err(FrameError::PayloadTooLarge {
                actual: payload_len,
                maximum: DEFAULT_MAX_PAYLOAD,
            });
        }
        let payload_len = u32::try_from(payload_len).map_err(|_| FrameError::LengthOverflow)?;
        Ok(Self {
            version: PROTOCOL_VERSION,
            message_type,
            flags: 0,
            stream_id,
            payload_len,
        })
    }

    pub fn encode(self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[0..4].copy_from_slice(&MAGIC);
        out[4] = self.version;
        out[5] = self.message_type as u8;
        out[6..8].copy_from_slice(&self.flags.to_be_bytes());
        out[8..12].copy_from_slice(&self.stream_id.to_be_bytes());
        out[12..16].copy_from_slice(&self.payload_len.to_be_bytes());
        out
    }

    pub fn decode(bytes: &[u8], max_payload: usize) -> Result<Self, FrameError> {
        if bytes.len() != HEADER_LEN {
            return Err(FrameError::InvalidHeaderLength(bytes.len()));
        }
        if bytes[0..4] != MAGIC {
            return Err(FrameError::BadMagic);
        }
        let version = bytes[4];
        if version != PROTOCOL_VERSION {
            return Err(FrameError::UnsupportedVersion(version));
        }
        let message_type = MessageType::try_from(bytes[5])?;
        let flags = u16::from_be_bytes([bytes[6], bytes[7]]);
        if flags != 0 {
            return Err(FrameError::ReservedFlags(flags));
        }
        let stream_id = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        let payload_len = u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        let payload_len_usize = payload_len as usize;
        let effective_max = max_payload.min(DEFAULT_MAX_PAYLOAD);
        if payload_len_usize > effective_max {
            return Err(FrameError::PayloadTooLarge {
                actual: payload_len_usize,
                maximum: effective_max,
            });
        }
        Ok(Self {
            version,
            message_type,
            flags,
            stream_id,
            payload_len,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub header: Header,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(
        message_type: MessageType,
        stream_id: u32,
        payload: Vec<u8>,
    ) -> Result<Self, FrameError> {
        let header = Header::new(message_type, stream_id, payload.len())?;
        Ok(Self { header, payload })
    }

    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        if self.payload.len() != self.header.payload_len as usize {
            return Err(FrameError::LengthMismatch {
                declared: self.header.payload_len as usize,
                actual: self.payload.len(),
            });
        }
        if self.header.version != PROTOCOL_VERSION {
            return Err(FrameError::UnsupportedVersion(self.header.version));
        }
        if self.header.flags != 0 {
            return Err(FrameError::ReservedFlags(self.header.flags));
        }
        if self.payload.len() > DEFAULT_MAX_PAYLOAD {
            return Err(FrameError::PayloadTooLarge {
                actual: self.payload.len(),
                maximum: DEFAULT_MAX_PAYLOAD,
            });
        }
        let mut out = Vec::with_capacity(HEADER_LEN + self.payload.len());
        out.extend_from_slice(&self.header.encode());
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    pub fn decode(bytes: &[u8], max_payload: usize) -> Result<Self, FrameError> {
        if bytes.len() < HEADER_LEN {
            return Err(FrameError::TruncatedFrame);
        }
        let header = Header::decode(&bytes[..HEADER_LEN], max_payload)?;
        let expected = HEADER_LEN
            .checked_add(header.payload_len as usize)
            .ok_or(FrameError::LengthOverflow)?;
        if bytes.len() != expected {
            return Err(FrameError::LengthMismatch {
                declared: expected,
                actual: bytes.len(),
            });
        }
        Ok(Self {
            header,
            payload: bytes[HEADER_LEN..].to_vec(),
        })
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FrameError {
    #[error("invalid header length: {0}")]
    InvalidHeaderLength(usize),
    #[error("frame is shorter than its fixed header")]
    TruncatedFrame,
    #[error("invalid ABP magic")]
    BadMagic,
    #[error("unsupported protocol version: {0}")]
    UnsupportedVersion(u8),
    #[error("unknown message type: {0}")]
    UnknownMessageType(u8),
    #[error("reserved flags must be zero, got {0:#06x}")]
    ReservedFlags(u16),
    #[error("payload length {actual} exceeds limit {maximum}")]
    PayloadTooLarge { actual: usize, maximum: usize },
    #[error("declared length {declared} does not match actual length {actual}")]
    LengthMismatch { declared: usize, actual: usize },
    #[error("length conversion or arithmetic overflow")]
    LengthOverflow,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_data_frame_matches_published_vector() {
        let frame = Frame::new(MessageType::Data, 42, b"hello ABP".to_vec()).unwrap();
        let encoded = frame.encode().unwrap();
        assert_eq!(
            encoded,
            [
                0x41, 0x42, 0x50, 0x31, 0x01, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x2a, 0x00, 0x00,
                0x00, 0x09, b'h', b'e', b'l', b'l', b'o', b' ', b'A', b'B', b'P',
            ]
        );
    }

    #[test]
    fn frame_round_trip() {
        let frame = Frame::new(MessageType::Data, 42, b"hello ABP".to_vec()).unwrap();
        let encoded = frame.encode().unwrap();
        let decoded = Frame::decode(&encoded, DEFAULT_MAX_PAYLOAD).unwrap();
        assert_eq!(decoded, frame);
    }

    #[test]
    fn auth_and_open_message_types_are_recognized() {
        assert_eq!(MessageType::try_from(9), Ok(MessageType::Auth));
        assert_eq!(MessageType::try_from(10), Ok(MessageType::AuthOk));
        assert_eq!(MessageType::try_from(11), Ok(MessageType::Open));
        assert_eq!(MessageType::try_from(12), Ok(MessageType::OpenOk));
    }

    #[test]
    fn rejects_bad_magic() {
        let mut header = Header::new(MessageType::Ping, 0, 0).unwrap().encode();
        header[0] = b'X';
        assert_eq!(
            Header::decode(&header, DEFAULT_MAX_PAYLOAD),
            Err(FrameError::BadMagic)
        );
    }

    #[test]
    fn rejects_unknown_message_type() {
        let mut header = Header::new(MessageType::Ping, 0, 0).unwrap().encode();
        header[5] = 255;
        assert_eq!(
            Header::decode(&header, DEFAULT_MAX_PAYLOAD),
            Err(FrameError::UnknownMessageType(255))
        );
    }

    #[test]
    fn rejects_nonzero_reserved_flags() {
        let mut header = Header::new(MessageType::Ping, 0, 0).unwrap().encode();
        header[7] = 1;
        assert_eq!(
            Header::decode(&header, DEFAULT_MAX_PAYLOAD),
            Err(FrameError::ReservedFlags(1))
        );
    }

    #[test]
    fn rejects_payload_over_limit_before_payload_allocation() {
        let mut header = Header::new(MessageType::Data, 0, 0).unwrap().encode();
        header[12..16].copy_from_slice(&4096u32.to_be_bytes());
        assert_eq!(
            Header::decode(&header, 1024),
            Err(FrameError::PayloadTooLarge {
                actual: 4096,
                maximum: 1024
            })
        );
    }

    #[test]
    fn configured_limit_cannot_exceed_protocol_maximum() {
        let mut header = Header::new(MessageType::Data, 0, 0).unwrap().encode();
        let oversized = (DEFAULT_MAX_PAYLOAD as u32) + 1;
        header[12..16].copy_from_slice(&oversized.to_be_bytes());
        assert_eq!(
            Header::decode(&header, usize::MAX),
            Err(FrameError::PayloadTooLarge {
                actual: oversized as usize,
                maximum: DEFAULT_MAX_PAYLOAD
            })
        );
    }

    #[test]
    fn rejects_trailing_bytes() {
        let frame = Frame::new(MessageType::Ping, 0, vec![]).unwrap();
        let mut encoded = frame.encode().unwrap();
        encoded.push(0);
        assert!(matches!(
            Frame::decode(&encoded, DEFAULT_MAX_PAYLOAD),
            Err(FrameError::LengthMismatch { .. })
        ));
    }
}
