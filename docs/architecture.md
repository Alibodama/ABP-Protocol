# ABP Architecture

## Current implemented path

```text
Local application TCP socket       Local application UDP socket
          |                                      |
    abp-forward or abp-socks               abp-socks UDP relay
          |                                      |
       TCP socket <----- SOCKS5 UDP datagrams ---+
          |                                      |
 TLS 1.3 (rustls; server certificate and hostname validation)
          |
 ABP/1 authentication + frame codec
          |
      server-side exact IP:port allowlist
          |                         |
      TCP socket                UDP socket
          |                         |
 configured upstream       configured UDP service
        TCP service

SOCKS5 UDP datagrams are encapsulated in ABP Data frames over TLS/TCP; they are not carried by a raw UDP tunnel.
```

## Crates

- `abp-wire` owns the fixed frame header, message identifiers, and strict payload parsing.
- `abp-crypto` contains an experimental ChaCha20-Poly1305 ordered-record primitive. It is not used by the current TCP profile.
- `abp-node` owns TLS configuration, TCP forwarding, SOCKS5 TCP CONNECT and UDP ASSOCIATE relaying, token authentication, echo mode, CLI binaries, and integration tests.

## Security boundary

The working transport delegates key agreement, transcript authentication, traffic-key derivation, record protection, and server certificate proof to TLS 1.3 via rustls. ABP adds framing, bearer authorization, and explicitly authorized TCP or UDP destination requests inside that protected channel. The application token is not a replacement for server certificate verification. All client binaries accept an IP literal or DNS host:port for the server endpoint; DNS resolution is bounded by a timeout.

## Forwarding and resource controls

The server only forwards to literal IP:port values listed in ABP_ALLOWED_TARGETS. TCP CONNECT domain names are resolved on the client; UDP ASSOCIATE domain names are resolved on the server and every datagram's selected IP:port must be allowlisted. The SOCKS5 UDP datagrams travel over TLS/TCP, so delivery is reliable and ordered but subject to TCP head-of-line blocking. The SOCKS5 and fixed-target local listeners have no local password authentication; their binaries reject non-loopback bind addresses.

The server limits concurrent connections to 128, the TLS handshake and target connect to 10 seconds, frame/stream I/O to 300 seconds, and each payload to 1 MiB. The current alpha supports stream ID 0 only.

A production service will also need per-user quotas, per-IP rate limiting, a credential lifecycle, abuse monitoring, service hardening, and a reviewed deployment profile.

## Planned evolution

Next implement a stable identity and credential model, then system-specific clients. System-wide VPN clients require TUN/TAP or platform VPN APIs and are separate from this TCP forwarder. Raw UDP transport, QUIC, and system-wide TUN/TAP routing remain separate design decisions and must not be added without tests for congestion, flow control, loss, replay, and connection migration.
