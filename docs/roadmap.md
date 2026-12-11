# Roadmap and acceptance gates

## Alpha 0.1 — framed TCP proof (current)

- [x] Rust workspace and strict ABP frame parser.
- [x] Experimental ChaCha20-Poly1305 record primitive, isolated from the working transport.
- [x] TLS 1.3 TCP server and client.
- [x] Server certificate validation and bearer-token authentication.
- [x] Data echo, Ping/Pong, Close, and connection/resource limits.
- [x] Unit and end-to-end tests for real local TLS client/server communication.
- [x] CI formatting, Clippy, tests, and release builds on Linux, Windows, and macOS.
- [ ] Independent protocol and security review.

## Alpha 0.2 — identity and control plane

- [ ] Per-user credentials, rotation, revocation, and authentication policy.
- [ ] Management API with least-privilege access.
- [ ] Server metrics, audit-safe operational logs, and per-client quotas.
- [ ] Server config file and hardened service installation.

## Alpha 0.3 — actual data plane

- [ ] Define the forwarding model and address/route semantics.
- [ ] Implement bounded TCP forwarding and explicit destination authorization.
- [ ] Integration tests proving forwarding between real endpoints.
- [ ] DNS behavior and timeout/cancellation tests.
- [ ] UDP only after loss, replay, flow-control, and resource behavior are specified.

## Beta — platform clients

- [ ] Linux TUN client.
- [ ] Windows client using supported tunnel APIs and signed driver/package decisions.
- [ ] Android VPNService client.
- [ ] macOS Network Extension client subject to signing and entitlements.
- [ ] Automated platform builds and usability/security tests.
- [ ] QUIC evaluation only after transport requirements are written and tested.

## 1.0 release gates

No stable release until the data plane, server/client interoperability, credential lifecycle, resource controls, supported platform builds, installation steps, protocol conformance suite, fuzzing, and independent security assessment are complete. Publish performance claims only with reproducible measurements.
