# ABP Architecture

## Current implemented path

```text
Local application TCP socket
          |
      abp-forward
          |
      TCP socket
          |
 TLS 1.3 (rustls; server certificate and hostname validation)
          |
 ABP/1 authentication + frame codec
          |
 server-side literal IP:port allowlist
          |
      TCP socket
          |
    configured upstream service
```

## Crates

- `abp-wire` owns the fixed frame header, message identifiers, and strict payload parsing.
- `abp-crypto` contains an experimental ChaCha20-Poly1305 ordered-record primitive. It is not used by the current TCP profile.
- `abp-node` owns TLS configuration, TCP connection handling, token authentication, echo and forwarding modes, client/server binaries, and integration tests.

## Security boundary

The working transport delegates key agreement, transcript authentication, traffic-key derivation, record protection, and server certificate proof to TLS 1.3 via rustls. ABP adds framing, bearer authorization, and an explicitly authorized TCP destination request inside that protected channel. The application token is not a replacement for server certificate verification.

## Forwarding and resource controls

The server only connects to literal IP:port values listed in ABP_ALLOWED_TARGETS; this avoids accepting arbitrary hostnames and reduces open-proxy and DNS-rebinding risks. The server limits concurrent connections to 128, the TLS handshake and target connect to 10 seconds, frame/stream I/O to 300 seconds, and each payload to 1 MiB. The current alpha supports stream ID 0 only.

A production service will also need per-user quotas, per-IP rate limiting, a credential lifecycle, abuse monitoring, service hardening, and a reviewed deployment profile.

## Planned evolution

Next implement a stable identity and credential model, then a multi-destination proxy interface and system-specific clients. System-wide VPN clients require TUN/TAP or platform VPN APIs and are separate from this TCP forwarder. UDP and QUIC remain separate transport design decisions and must not be added without tests for congestion, flow control, loss, replay, and connection migration.
