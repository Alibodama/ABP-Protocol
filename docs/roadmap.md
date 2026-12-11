# Roadmap and acceptance gates

## Alpha 0.1 — foundation (current source baseline)

- [x] Rust workspace with wire and crypto foundation crates.
- [x] Strict ABP/0.1 frame parser/encoder and tests.
- [x] Ordered AEAD record primitive and tests.
- [x] Initial architecture, protocol draft, security model, and threat model.
- [ ] Build/test verification on GitHub Actions.
- [ ] Independent protocol and cryptography review.

## Alpha 0.2 — authenticated session

- [ ] Threat-model review and stable handshake design.
- [ ] Authenticated ephemeral key exchange and transcript binding.
- [ ] HKDF-based directional key schedule and key confirmation.
- [ ] Key/nonce uniqueness and rekey lifecycle enforced in APIs.
- [ ] Handshake, tamper, downgrade, replay, and state-machine tests.

## Alpha 0.3 — end-to-end TCP proof

- [ ] Async framed I/O with bounded allocation and deadlines.
- [ ] Linux TCP server and CLI client using the same implementation.
- [ ] Mutual authentication and encrypted message exchange.
- [ ] Local end-to-end integration tests and graceful shutdown.

## Beta — transports and clients

- [ ] UDP behavior and explicit loss/reordering policy.
- [ ] QUIC adapter evaluation and interoperability tests.
- [ ] Linux client packaging.
- [ ] Windows client and Android VPNService implementation after core API stabilizes.
- [ ] macOS Network Extension implementation subject to signing/entitlements.
- [ ] Manager API/UI with least-privilege authentication.

## 1.0 release gates

No stable release until a real client/server exchange succeeds, security review is complete, supported builds and CI pass, installation steps are reproducible, resource limits and recovery are validated, and security limitations are independently reviewed. No benchmark claims without reproducible measurements.
