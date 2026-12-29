//! SOCKS5 UDP datagram encoding and validation (RFC 1928).
use anyhow::{bail, Result};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

pub const MAX_SOCKS_UDP_DATAGRAM: usize = 65_507;

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedDatagram<'a> {
    pub host: String,
    pub port: u16,
    pub payload: &'a [u8],
}

/// Parses a complete SOCKS5 UDP request datagram. Fragmentation is rejected:
/// ABP deliberately does not reassemble SOCKS5 FRAG sequences.
pub fn parse_datagram(packet: &[u8]) -> Result<ParsedDatagram<'_>> {
    if packet.len() < 4 || packet[..2] != [0, 0] {
        bail!("invalid SOCKS5 UDP reserved field");
    }
    if packet[2] != 0 {
        bail!("fragmented SOCKS5 UDP datagrams are not supported");
    }

    let (host, offset) = match packet[3] {
        0x01 => {
            if packet.len() < 10 {
                bail!("truncated SOCKS5 UDP IPv4 address");
            }
            let address = Ipv4Addr::new(packet[4], packet[5], packet[6], packet[7]);
            (address.to_string(), 8)
        }
        0x04 => {
            if packet.len() < 22 {
                bail!("truncated SOCKS5 UDP IPv6 address");
            }
            let mut octets = [0u8; 16];
            octets.copy_from_slice(&packet[4..20]);
            (Ipv6Addr::from(octets).to_string(), 20)
        }
        0x03 => {
            if packet.len() < 5 {
                bail!("truncated SOCKS5 UDP domain length");
            }
            let length = packet[4] as usize;
            if length == 0 || length > 253 || packet.len() < 5 + length + 2 {
                bail!("invalid or truncated SOCKS5 UDP domain");
            }
            let domain = std::str::from_utf8(&packet[5..5 + length])?;
            if domain.is_empty() || domain.bytes().any(|byte| byte.is_ascii_whitespace()) {
                bail!("invalid SOCKS5 UDP domain name");
            }
            (domain.to_owned(), 5 + length)
        }
        _ => bail!("unsupported SOCKS5 UDP address type"),
    };

    let port_end = offset
        .checked_add(2)
        .ok_or_else(|| anyhow::anyhow!("SOCKS5 UDP length overflow"))?;
    if packet.len() < port_end {
        bail!("truncated SOCKS5 UDP destination port");
    }
    let port = u16::from_be_bytes([packet[offset], packet[offset + 1]]);
    if port == 0 {
        bail!("SOCKS5 UDP destination port must be non-zero");
    }
    if packet.len() > MAX_SOCKS_UDP_DATAGRAM {
        bail!("SOCKS5 UDP datagram exceeds the UDP payload limit");
    }

    Ok(ParsedDatagram {
        host,
        port,
        payload: &packet[port_end..],
    })
}

/// Encodes a received upstream datagram as a SOCKS5 UDP response.
pub fn encode_datagram(source: SocketAddr, payload: &[u8]) -> Result<Vec<u8>> {
    let mut packet = Vec::with_capacity(payload.len() + 22);
    packet.extend_from_slice(&[0, 0, 0]);
    match source {
        SocketAddr::V4(address) => {
            packet.push(0x01);
            packet.extend_from_slice(&address.ip().octets());
            packet.extend_from_slice(&address.port().to_be_bytes());
        }
        SocketAddr::V6(address) => {
            packet.push(0x04);
            packet.extend_from_slice(&address.ip().octets());
            packet.extend_from_slice(&address.port().to_be_bytes());
        }
    }
    packet.extend_from_slice(payload);
    if packet.len() > MAX_SOCKS_UDP_DATAGRAM {
        bail!("upstream UDP datagram is too large for SOCKS5 encapsulation");
    }
    Ok(packet)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipv4_socks_udp_datagram() {
        let packet = [0, 0, 0, 1, 203, 0, 113, 8, 0x01, 0xbb, b'h', b'i'];
        let parsed = parse_datagram(&packet).unwrap();
        assert_eq!(parsed.host, "203.0.113.8");
        assert_eq!(parsed.port, 443);
        assert_eq!(parsed.payload, b"hi");
    }

    #[test]
    fn parses_domain_socks_udp_datagram() {
        let packet = [
            0, 0, 0, 3, 11, b'e', b'x', b'a', b'm', b'p', b'l', b'e', b'.', b'c', b'o', b'm', 0,
            53, 1,
        ];
        let parsed = parse_datagram(&packet).unwrap();
        assert_eq!(parsed.host, "example.com");
        assert_eq!(parsed.port, 53);
        assert_eq!(parsed.payload, &[1]);
    }

    #[test]
    fn encodes_ipv4_response_datagram() {
        let source: SocketAddr = "198.51.100.10:53".parse().unwrap();
        let encoded = encode_datagram(source, b"answer").unwrap();
        let parsed = parse_datagram(&encoded).unwrap();
        assert_eq!(parsed.host, "198.51.100.10");
        assert_eq!(parsed.port, 53);
        assert_eq!(parsed.payload, b"answer");
    }

    #[test]
    fn parses_ipv6_socks_udp_datagram() {
        let mut packet = vec![0, 0, 0, 4];
        packet.extend_from_slice(&Ipv6Addr::LOCALHOST.octets());
        packet.extend_from_slice(&53u16.to_be_bytes());
        packet.extend_from_slice(b"ipv6");
        let parsed = parse_datagram(&packet).unwrap();
        assert_eq!(parsed.host, "::1");
        assert_eq!(parsed.port, 53);
        assert_eq!(parsed.payload, b"ipv6");
    }

    #[test]
    fn encodes_ipv6_response_datagram() {
        let source: SocketAddr = "[2001:db8::53]:53".parse().unwrap();
        let encoded = encode_datagram(source, b"answer").unwrap();
        let parsed = parse_datagram(&encoded).unwrap();
        assert_eq!(parsed.host, "2001:db8::53");
        assert_eq!(parsed.port, 53);
        assert_eq!(parsed.payload, b"answer");
    }

    #[test]
    fn rejects_fragmented_datagrams() {
        let packet = [0, 0, 1, 1, 127, 0, 0, 1, 0, 53];
        assert!(parse_datagram(&packet).is_err());
    }

    #[test]
    fn rejects_reserved_bytes_and_zero_port() {
        let reserved = [1, 0, 0, 1, 127, 0, 0, 1, 0, 53];
        let zero_port = [0, 0, 0, 1, 127, 0, 0, 1, 0, 0];
        assert!(parse_datagram(&reserved).is_err());
        assert!(parse_datagram(&zero_port).is_err());
    }

    #[test]
    fn rejects_datagrams_larger_than_the_udp_payload_limit() {
        let mut packet = vec![0, 0, 0, 1, 127, 0, 0, 1, 0x01, 0xbb];
        packet.resize(MAX_SOCKS_UDP_DATAGRAM + 1, b'x');
        assert!(parse_datagram(&packet).is_err());
    }

    #[test]
    fn accepts_the_largest_supported_ipv4_socks_datagram() {
        let mut packet = vec![0, 0, 0, 1, 127, 0, 0, 1, 0x01, 0xbb];
        packet.resize(MAX_SOCKS_UDP_DATAGRAM, b'x');
        let parsed = parse_datagram(&packet).unwrap();
        assert_eq!(parsed.port, 443);
        assert_eq!(parsed.payload.len(), MAX_SOCKS_UDP_DATAGRAM - 10);
    }

    #[test]
    fn truncated_prefixes_never_panic() {
        let packet = [
            0, 0, 0, 3, 11, b'e', b'x', b'a', b'm', b'p', b'l', b'e', b'.', b'c', b'o', b'm', 0,
            53, 1,
        ];
        for end in 0..packet.len() {
            let _ = parse_datagram(&packet[..end]);
        }
    }

    #[test]
    fn rejects_invalid_domain_names_and_address_types() {
        let empty_domain = [0, 0, 0, 3, 0, 0, 53];
        let whitespace_domain = [0, 0, 0, 3, 3, b'a', b' ', b'b', 0, 53];
        let invalid_utf8_domain = [0, 0, 0, 3, 1, 0xff, 0, 53];
        let unknown_address_type = [0, 0, 0, 0x7f, 127, 0, 0, 1, 0, 53];

        assert!(parse_datagram(&empty_domain).is_err());
        assert!(parse_datagram(&whitespace_domain).is_err());
        assert!(parse_datagram(&invalid_utf8_domain).is_err());
        assert!(parse_datagram(&unknown_address_type).is_err());
    }

    #[test]
    fn rejects_oversized_encoded_responses() {
        let source: SocketAddr = "192.0.2.1:53".parse().unwrap();
        let payload = vec![0u8; MAX_SOCKS_UDP_DATAGRAM];
        assert!(encode_datagram(source, &payload).is_err());
    }

}
