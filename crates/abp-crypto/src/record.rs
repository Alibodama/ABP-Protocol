use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    ChaCha20Poly1305, Nonce,
};
use thiserror::Error;
use zeroize::Zeroizing;

const DOMAIN: &[u8] = b"ABP/0.1 record";
const KEY_LEN: usize = 32;
const NONCE_PREFIX_LEN: usize = 4;
const SEQUENCE_LEN: usize = 8;
const TAG_LEN: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TrafficDirection {
    ClientToServer = 1,
    ServerToClient = 2,
}

/// Encrypts ordered records for one traffic direction.
///
/// A new sealer must be created for each session with a unique key/prefix pair.
pub struct RecordSealer {
    key: Zeroizing<[u8; KEY_LEN]>,
    nonce_prefix: [u8; NONCE_PREFIX_LEN],
    direction: TrafficDirection,
    next_sequence: u64,
}

/// Decrypts ordered records for one traffic direction and rejects replay or reordering.
pub struct RecordOpener {
    key: Zeroizing<[u8; KEY_LEN]>,
    nonce_prefix: [u8; NONCE_PREFIX_LEN],
    direction: TrafficDirection,
    next_sequence: u64,
}

impl RecordSealer {
    pub fn new(
        key: [u8; KEY_LEN],
        nonce_prefix: [u8; NONCE_PREFIX_LEN],
        direction: TrafficDirection,
    ) -> Self {
        Self {
            key: Zeroizing::new(key),
            nonce_prefix,
            direction,
            next_sequence: 0,
        }
    }

    /// Returns `sequence_number || ciphertext || authentication_tag`.
    pub fn seal(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, RecordError> {
        let sequence = self.next_sequence;
        let next = sequence
            .checked_add(1)
            .ok_or(RecordError::CounterExhausted)?;
        let nonce_bytes = make_nonce(self.nonce_prefix, sequence);
        let nonce = Nonce::try_from(nonce_bytes.as_slice())
            .map_err(|_| RecordError::InvalidNonce)?;
        let aad = make_aad(self.direction, sequence);
        let cipher =
            ChaCha20Poly1305::new_from_slice(&self.key[..]).map_err(|_| RecordError::InvalidKey)?;
        let ciphertext = cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .map_err(|_| RecordError::EncryptionFailed)?;

        let mut record = Vec::with_capacity(SEQUENCE_LEN + ciphertext.len());
        record.extend_from_slice(&sequence.to_be_bytes());
        record.extend_from_slice(&ciphertext);
        self.next_sequence = next;
        Ok(record)
    }
}

impl RecordOpener {
    pub fn new(
        key: [u8; KEY_LEN],
        nonce_prefix: [u8; NONCE_PREFIX_LEN],
        direction: TrafficDirection,
    ) -> Self {
        Self {
            key: Zeroizing::new(key),
            nonce_prefix,
            direction,
            next_sequence: 0,
        }
    }

    pub fn open(&mut self, record: &[u8]) -> Result<Vec<u8>, RecordError> {
        if record.len() < SEQUENCE_LEN + TAG_LEN {
            return Err(RecordError::RecordTooShort);
        }
        let sequence_bytes: [u8; SEQUENCE_LEN] = record[..SEQUENCE_LEN]
            .try_into()
            .map_err(|_| RecordError::RecordTooShort)?;
        let received_sequence = u64::from_be_bytes(sequence_bytes);
        if received_sequence != self.next_sequence {
            return Err(RecordError::SequenceMismatch {
                expected: self.next_sequence,
                received: received_sequence,
            });
        }
        let next = self
            .next_sequence
            .checked_add(1)
            .ok_or(RecordError::CounterExhausted)?;
        let nonce_bytes = make_nonce(self.nonce_prefix, received_sequence);
        let nonce = Nonce::try_from(nonce_bytes.as_slice())
            .map_err(|_| RecordError::InvalidNonce)?;
        let aad = make_aad(self.direction, received_sequence);
        let cipher =
            ChaCha20Poly1305::new_from_slice(&self.key[..]).map_err(|_| RecordError::InvalidKey)?;
        let plaintext = cipher
            .decrypt(
                &nonce,
                Payload {
                    msg: &record[SEQUENCE_LEN..],
                    aad: &aad,
                },
            )
            .map_err(|_| RecordError::AuthenticationFailed)?;
        self.next_sequence = next;
        Ok(plaintext)
    }
}

fn make_nonce(prefix: [u8; NONCE_PREFIX_LEN], sequence: u64) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[..NONCE_PREFIX_LEN].copy_from_slice(&prefix);
    nonce[NONCE_PREFIX_LEN..].copy_from_slice(&sequence.to_be_bytes());
    nonce
}

fn make_aad(direction: TrafficDirection, sequence: u64) -> Vec<u8> {
    let mut aad = Vec::with_capacity(DOMAIN.len() + 1 + SEQUENCE_LEN);
    aad.extend_from_slice(DOMAIN);
    aad.push(direction as u8);
    aad.extend_from_slice(&sequence.to_be_bytes());
    aad
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RecordError {
    #[error("record is shorter than sequence number plus authentication tag")]
    RecordTooShort,
    #[error("sequence mismatch: expected {expected}, received {received}")]
    SequenceMismatch { expected: u64, received: u64 },
    #[error("record sequence counter exhausted; establish a new session")]
    CounterExhausted,
    #[error("record authentication failed")]
    AuthenticationFailed,
    #[error("record encryption failed")]
    EncryptionFailed,
    #[error("invalid key length")]
    InvalidKey,
    #[error("invalid 96-bit nonce length")]
    InvalidNonce,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair() -> (RecordSealer, RecordOpener) {
        let key = [0x5Au8; KEY_LEN];
        let prefix = [0x11u8; NONCE_PREFIX_LEN];
        (
            RecordSealer::new(key, prefix, TrafficDirection::ClientToServer),
            RecordOpener::new(key, prefix, TrafficDirection::ClientToServer),
        )
    }

    #[test]
    fn encrypts_and_decrypts_ordered_records() {
        let (mut sealer, mut opener) = pair();
        let first = sealer.seal(b"first payload").unwrap();
        let second = sealer.seal(b"second payload").unwrap();
        assert_eq!(opener.open(&first).unwrap(), b"first payload");
        assert_eq!(opener.open(&second).unwrap(), b"second payload");
    }

    #[test]
    fn rejects_tampering_without_advancing_sequence() {
        let (mut sealer, mut opener) = pair();
        let mut record = sealer.seal(b"authenticated data").unwrap();
        let last = record.len() - 1;
        record[last] ^= 0x80;
        assert_eq!(opener.open(&record), Err(RecordError::AuthenticationFailed));
        let (mut fresh_sealer, _) = pair();
        let valid = fresh_sealer.seal(b"authenticated data").unwrap();
        assert_eq!(opener.open(&valid).unwrap(), b"authenticated data");
    }

    #[test]
    fn rejects_replay() {
        let (mut sealer, mut opener) = pair();
        let record = sealer.seal(b"once").unwrap();
        assert_eq!(opener.open(&record).unwrap(), b"once");
        assert_eq!(
            opener.open(&record),
            Err(RecordError::SequenceMismatch {
                expected: 1,
                received: 0
            })
        );
    }

    #[test]
    fn rejects_wrong_direction() {
        let key = [7u8; KEY_LEN];
        let prefix = [3u8; NONCE_PREFIX_LEN];
        let mut sealer = RecordSealer::new(key, prefix, TrafficDirection::ClientToServer);
        let mut opener = RecordOpener::new(key, prefix, TrafficDirection::ServerToClient);
        let record = sealer.seal(b"direction bound").unwrap();
        assert_eq!(opener.open(&record), Err(RecordError::AuthenticationFailed));
    }

    #[test]
    fn rejects_short_record() {
        let (_, mut opener) = pair();
        assert_eq!(opener.open(&[0; 7]), Err(RecordError::RecordTooShort));
    }
}
