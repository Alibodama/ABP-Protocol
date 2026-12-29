# Roadmap and acceptance gates

## Alpha 0.1 — authenticated TCP transport (current)

- [x] Rust workspace and strict ABP frame parser.
- [x] Experimental ChaCha20-Poly1305 record primitive, isolated from the working transport.
- [x] TLS 1.3 TCP server and authenticated command-line client.
- [x] Server certificate validation and high-entropy bearer-token authentication.
- [x] Data echo, Ping/Pong, Open/OpenOk, and Close messages.
- [x] Local fixed-target TCP forwarder with exact server-side allowlisting.
- [x] Local SOCKS5 no-auth CONNECT and UDP ASSOCIATE client using the same exact IP:port allowlist.
- [x] Unit and end-to-end tests for TLS client/server, TCP forwarding, and SOCKS5 UDP datagram round trips.
- [x] Coverage-guided fuzz harnesses for ABP frame decoding and SOCKS5 UDP parsing/encoding, with bounded scheduled/PR campaigns.
- [x] Process-level integration test launches all four shipped CLI programs and verifies echo, TCP forwarding, SOCKS5 CONNECT, and UDP ASSOCIATE on Linux, Windows, and macOS.
- [x] CI formatting, Clippy, unit/integration/process tests, dependency audit, MSRV, Docker smoke test, and release binaries on Linux, Windows, and macOS.
- [ ] TLS/session-state fuzz harnesses, independent protocol and security review.

## Alpha 0.2 — identity and control plane

- [x] Bounded set of 1–256 active bearer tokens with constant-time digest checks and restart-based rotation/revocation (shared destination policy only).
- [ ] Per-user identity, per-token authorization policy, live revocation, and authenticated credential-management API.
- [ ] Management API with least-privilege access.
- [ ] Server metrics, audit-safe operational logs, and per-client quotas.
- [ ] Server config file and hardened service installation.

## Alpha 0.3 — system-wide data plane

- [ ] Define cross-platform routing and address semantics.
- [ ] Linux TUN client with integration tests.
- [ ] Windows client using supported tunnel APIs and signed driver/package decisions.
- [ ] Android VPNService client.
- [ ] macOS Network Extension client subject to signing and entitlements.
- [ ] DNS handling and explicit UDP forwarding policy.

## Beta — additional transports and clients

- [x] SOCKS5 UDP ASSOCIATE over the authenticated TLS/TCP stream with per-datagram allowlist enforcement. UDP is reliable but inherits TCP head-of-line blocking; raw UDP transport and loss/reordering behavior remain future work.
- [ ] QUIC adapter evaluation and interoperability tests.
- [ ] Per-client identity and destination policy.
- [ ] Automated platform builds and usability/security tests.
- [ ] Manager API/UI with least-privilege authentication.

## 1.0 release gates

No stable release until system-wide networking, per-user credential lifecycle, resource controls, supported platform clients, installation steps, protocol conformance suite, fuzzing, and independent security assessment are complete. Publish performance claims only with reproducible measurements.

## Completed in 0.1.0-alpha.2

- Configuration file validation (`abp-config`).
- Loopback status endpoint and `abp-manager` diagnostics command.
- Framing microbenchmark with a measured, non-network result.

Still not done: Android VPNService, Windows GUI, Linux TUN, macOS Network Extension, per-user authorization, live credential management, QUIC transport, and an independent security audit.
