# ABP Architecture

## Current implemented path

```text
ABP CLI client
     |
  TCP socket
     |
 TLS 1.3 (rustls; server certificate and hostname validation)
     |
 ABP/1 frames
     |
 bearer-token authorization
     |
 Data / Ping / Pong / Close
     |
 ABP CLI server (echo response; no packet forwarding)
```

## Crates

- `abp-wire` owns the fixed frame header and strict payload parsing.
- `abp-crypto` contains an experimental ChaCha20-Poly1305 ordered-record primitive. It is not used by the current TCP profile.
- `abp-node` owns TLS configuration, TCP connection handling, token authentication, the client, the server, and local end-to-end tests.

## Security boundary

The working transport delegates key agreement, transcript authentication, traffic-key derivation, record protection, and server certificate proof to the mature TLS 1.3 implementation in rustls. ABP adds framing and bearer authorization inside that protected channel. The application token is not a replacement for server certificate verification.

## Resource controls

The server limits concurrent connections to 128, the TLS handshake to 10 seconds, each frame read/write operation to 300 seconds, and each payload to 1 MiB. The current alpha supports stream ID 0 only. A production service will also need rate limiting, per-user quotas, observability, resource accounting, token rotation/revocation, and a reviewed deployment profile.

## Planned evolution

First add a stable authentication/identity model and a real forwarding data plane. Then introduce system-specific clients using supported OS networking APIs. UDP and QUIC remain separate transport design decisions and must not be added without tests for congestion, flow control, loss, replay, and connection migration.
