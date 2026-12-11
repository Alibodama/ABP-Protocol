# Changelog

All notable changes to ABP are recorded here.

## 0.1.0-alpha.1 - unreleased source baseline

- Added a Rust workspace with `abp-wire` and `abp-crypto` crates.
- Added strict ABP/0.1 16-byte frame parsing and encoding.
- Added ChaCha20-Poly1305 ordered-record primitives with direction-bound AAD and replay/reordering checks.
- Added unit tests, threat/security documentation, and a CI workflow.
- No complete handshake, server, proxy/tunnel, GUI, or platform client is included.
