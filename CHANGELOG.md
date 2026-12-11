# Changelog

All notable changes to ABP are recorded here.

## 0.1.0-alpha.1 — experimental source baseline

- Added Rust workspace with abp-wire, abp-crypto, and abp-node crates.
- Added strict ABP frame parsing and encoding with bounded payload validation.
- Added an experimental ordered ChaCha20-Poly1305 record primitive.
- Added a runnable TLS 1.3 TCP server and CLI client.
- Added bearer-token authentication, Data echo, Ping/Pong, and Close messages.
- Added local TLS end-to-end tests and cross-platform CI.
- No IP packet forwarding, VPN/TUN, graphical apps, or management plane is included.
