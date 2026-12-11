# Changelog

All notable changes to ABP are recorded here.

## 0.1.0-alpha.1 — experimental source baseline

- Added Rust workspace with abp-wire, abp-crypto, and abp-node crates.
- Added strict ABP frame parsing and encoding with bounded payload validation.
- Added an experimental ordered ChaCha20-Poly1305 record primitive.
- Added a runnable TLS 1.3 TCP server, authenticated CLI client, fixed-target TCP forwarder, and local SOCKS5 CONNECT proxy.
- Added bearer-token authentication, Data echo, Ping/Pong, Open/OpenOk, and Close messages.
- Added server-side literal IP:port allowlisting for TCP forwarding.
- Added local TLS/TCP end-to-end tests and cross-platform CI binary artifacts.
- No system-wide IP tunnel, TUN/TAP, graphical apps, or management plane is included.
