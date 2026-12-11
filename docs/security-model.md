# Security Model

## Working TCP profile

- Uses TLS 1.3 only through rustls for ephemeral key agreement, server authentication, traffic-key derivation, and authenticated encrypted transport records.
- Client certificate validation uses a configured root store and the supplied DNS server name. Certificate verification is mandatory.
- Application authorization uses a bearer token sent only inside the TLS-protected channel.
- Tokens outside 32–512 bytes are rejected. Server-side comparison is performed on SHA-256 digests using constant-time equality.
- The server connects only to literal IP:port destinations explicitly listed in ABP_ALLOWED_TARGETS.
- The server limits connections to 128, handshakes and target connects to 10 seconds, frame/stream I/O to 300 seconds, and frame payloads to 1 MiB.
- Frame parsing rejects invalid magic/version/type, reserved flags, invalid lengths, trailing bytes, and unsupported stream IDs.

## Local SOCKS5 boundary

The SOCKS5 listener supports no-authentication CONNECT only. It has no local password or user authentication and must bind to loopback unless another local access-control mechanism is applied. Domain names are resolved on the client; the selected literal IP:port is still checked by the server allowlist. SOCKS5 BIND and UDP ASSOCIATE are not implemented.

## Experimental separate record primitive

The abp-crypto crate provides a ChaCha20-Poly1305 ordered-record primitive with direction-bound AAD and sequence checks. It is currently not integrated into abp-node. Its caller must provide unique directional keys and nonce prefixes. Do not use it as a deployable channel.

## Not yet implemented

- Per-user identities, authorization policies, token rotation, token revocation, and multi-user management.
- Mutual TLS client certificates.
- System-wide IP packet forwarding, TUN/TAP integration, route management, DNS proxying, UDP/QUIC transports, or Android/Windows/macOS graphical clients.
- Per-peer rate limiting, quotas, distributed abuse controls, and operational monitoring.
- Independent security audit, formal protocol analysis, or penetration testing.

## Deployment requirements

Use a 256-bit or stronger random token. Never pass it as a process command-line argument or commit it to source control. Protect the token and server private key with OS permissions or a secret manager. Use a publicly trusted certificate for real deployments. Restrict firewall access and run the server unprivileged. Allowlist only the destination IP:port pairs that clients are permitted to reach.

ABP is experimental and must not be advertised as independently audited or production-ready.

## Local listener boundary

The fixed-target forwarder and SOCKS5 client do not implement a separate local user/password handshake. Their listener addresses are therefore restricted in code to loopback IPs (127.0.0.1 and ::1); attempts to bind a LAN or public address are rejected. Do not patch out this guard without adding and testing a local authentication mechanism.
