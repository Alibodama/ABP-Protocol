# Security Model

## Working transport profile

The current ABP/1 data plane is an application protocol carried inside TLS 1.3 over TCP. The working implementation delegates server authentication, key establishment, traffic-key derivation, record protection, and integrity to rustls. ABP framing and application authorization operate inside that protected channel.

- TLS 1.3 is required; older TLS versions are not enabled.
- Clients use an explicit trust store and validate the server name. Certificate verification is mandatory.
- Application authorization uses a bearer token sent only after the TLS handshake.
- Tokens outside 32–512 bytes are rejected. The server accepts 1–256 active tokens through `ABP_SERVER_TOKENS` (comma-separated), with `ABP_SERVER_TOKEN` retained for single-token compatibility. It stores SHA-256 digests and compares every configured digest in constant time. This design assumes tokens are generated with at least 256 bits of entropy; a human password is not acceptable.
- Operators can stage rotation by adding a new token, migrating clients, then removing the old token and restarting the server. Removing a token and restarting revokes it. All active tokens still share the same destination allowlist; there are no per-user identities, per-token permissions, live revocation API, or mutual TLS client authentication.

TLS is the active cryptographic channel. The separate `abp-crypto` ordered ChaCha20-Poly1305 record primitive is experimental, caller-keyed, and not integrated into the working node. It is not an extra layer of protection and must not be used as a standalone transport.

## Destination authorization

The server accepts remote TCP forwarding only when the requested literal IP:port exactly matches an administrator-configured entry in `ABP_ALLOWED_TARGETS`.

For SOCKS5 UDP ASSOCIATE, complete SOCKS5 UDP datagrams are carried inside ABP Data frames over the authenticated TLS/TCP connection. The server resolves domain-name destinations and validates the resolved literal IP:port against the same allowlist for each datagram. This provides destination authorization, not a raw UDP tunnel: datagrams are delivered reliably and in order by TCP and therefore inherit TCP head-of-line blocking.

The allowlist is an explicit egress control, not a substitute for a host firewall. Administrators should limit both inbound access to the ABP listener and outbound access from the server to only the required networks and ports.

## Local proxy boundary

The fixed-target forwarder and SOCKS5 listener do not implement local user/password authentication. Their binaries reject non-loopback listener addresses, preventing accidental exposure as a LAN or public open proxy. Processes and users already able to connect to the same host's loopback interface may still use the local proxy; protect access to the host itself.

SOCKS5 currently supports no-authentication CONNECT and UDP ASSOCIATE. BIND and UDP fragmentation are not supported.

## Resource controls

The current server enforces:

- At most 128 concurrent ABP connections.
- A 10-second TLS handshake timeout.
- A 10-second upstream TCP connection timeout.
- A 300-second frame/stream I/O timeout.
- A 1 MiB maximum frame payload.
- A 10-second graceful-shutdown drain period before remaining sessions are aborted.

These limits reduce some resource-exhaustion risks but do not amount to comprehensive denial-of-service protection. There is no per-source-IP rate limiting, per-user quota, global abuse control plane, or production monitoring service.

## Not implemented

- System-wide IP packet forwarding or a TUN/TAP interface.
- Android VPNService, Windows tunnel GUI, Linux TUN client, or macOS Network Extension client.
- QUIC or raw UDP transport.
- Per-user identities, role-based authorization, per-token destination policy, live revocation, or a management API/UI.
- A formal protocol analysis, independent security audit, or penetration test.

The current forwarder and SOCKS5 proxy are not a system-wide VPN and must not be marketed as one.

## Deployment requirements

1. Generate one or more random tokens with at least 32 bytes of entropy each. Do not reuse a personal password.
2. Store `ABP_SERVER_TOKENS` and the TLS private key in an OS-protected secret file or secret manager. Restrict file permissions and never commit them.
3. Use a certificate with the correct DNS/IP Subject Alternative Name and a chain trusted by clients.
4. Keep client certificate and hostname verification enabled.
5. Allowlist only the exact destination IP:port pairs that clients need.
6. Apply host firewall rules to restrict inbound clients and outbound destinations.
7. Run the server as an unprivileged service account and apply container CPU, memory, process, and network limits where applicable.
8. Treat all active tokens as one authorization group: they share the same destination policy. Credential revocation requires removing the token from the configured set and restarting the server.
9. Review logs and operational access without collecting tokens, private keys, or application payloads.

ABP remains experimental. Do not use it for sensitive or production workloads until its protocol, implementation, operational model, and platform integrations have received independent review and the release gates in [the roadmap](roadmap.md) are satisfied.
