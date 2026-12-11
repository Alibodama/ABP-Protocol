//! ABP TCP node: TLS 1.3 transport, token authentication, and framed echo proof.
//!
//! This is the first usable network proof, not a VPN or general-purpose tunnel.
//! The cryptographic channel is provided by rustls TLS 1.3; ABP defines the
//! authenticated application frames carried inside that channel.

pub mod client;
pub mod protocol;
pub mod server;
pub mod socks5_udp;
pub mod tls;

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::{net::SocketAddr, time::Duration};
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

/// Resolves a server endpoint such as `vpn.example.com:8443` or
/// `127.0.0.1:8443` with a bounded DNS lookup.
pub async fn resolve_socket_addr(endpoint: &str) -> Result<SocketAddr> {
    let mut addresses =
        tokio::time::timeout(Duration::from_secs(10), tokio::net::lookup_host(endpoint))
            .await
            .context("resolving ABP server address timed out")?
            .context("resolving ABP server address")?;
    addresses
        .next()
        .ok_or_else(|| anyhow::anyhow!("ABP server address resolved to no IP addresses"))
}

/// Rejects non-loopback listener addresses for local proxies that do not
/// implement their own client authentication. This prevents an accidental
/// open proxy on a LAN or public interface.
pub fn ensure_loopback_listener(address: std::net::SocketAddr, label: &str) -> Result<()> {
    if !address.ip().is_loopback() {
        bail!("{label} must bind to a loopback address because local authentication is not implemented");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn resolves_server_dns_names_and_ip_literals() {
        let literal = resolve_socket_addr("127.0.0.1:8443").await.unwrap();
        assert_eq!(literal, "127.0.0.1:8443".parse().unwrap());

        let hostname = resolve_socket_addr("localhost:8443").await.unwrap();
        assert!(hostname.ip().is_loopback());
        assert_eq!(hostname.port(), 8443);

        assert!(resolve_socket_addr("not-a-valid-endpoint").await.is_err());
    }

    #[test]
    fn local_proxy_listeners_must_be_loopback() {
        assert!(ensure_loopback_listener("127.0.0.1:1080".parse().unwrap(), "proxy").is_ok());
        assert!(ensure_loopback_listener("[::1]:1080".parse().unwrap(), "proxy").is_ok());
        assert!(ensure_loopback_listener("0.0.0.0:1080".parse().unwrap(), "proxy").is_err());
        assert!(ensure_loopback_listener("192.0.2.10:1080".parse().unwrap(), "proxy").is_err());
        assert!(ensure_loopback_listener("[::]:1080".parse().unwrap(), "proxy").is_err());
    }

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
