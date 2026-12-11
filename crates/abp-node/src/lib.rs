//! ABP TCP node: TLS 1.3 transport, token authentication, and framed echo proof.
//!
//! This is the first usable network proof, not a VPN or general-purpose tunnel.
//! The cryptographic channel is provided by rustls TLS 1.3; ABP defines the
//! authenticated application frames carried inside that channel.

pub mod client;
pub mod protocol;
pub mod server;
pub mod tls;

use anyhow::{bail, Result};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub const MIN_TOKEN_LEN: usize = 32;
pub const MAX_TOKEN_LEN: usize = 512;

/// Hashes a high-entropy bearer token so long-lived server state does not retain
/// the original token bytes. Tokens shorter than 256 bits are rejected.
pub fn token_digest(token: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    if token.len() < MIN_TOKEN_LEN || token.len() > MAX_TOKEN_LEN {
        bail!("token length must be between 32 and 512 bytes");
    }
    let digest = Sha256::digest(token);
    let mut output = Zeroizing::new([0u8; 32]);
    output.copy_from_slice(&digest);
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_requires_at_least_256_bits() {
        assert!(token_digest(b"too-short").is_err());
    }

    #[test]
    fn token_digest_is_stable_and_zeroizing() {
        let token = b"0123456789abcdef0123456789abcdef";
        let first = token_digest(token).unwrap();
        let second = token_digest(token).unwrap();
        assert_eq!(&first[..], &second[..]);
    }
}
