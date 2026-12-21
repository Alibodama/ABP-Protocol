# Changelog

All notable changes to ABP are recorded here.

## Unreleased

- Added support for 1–256 active bearer-token credentials through `ABP_SERVER_TOKENS`, with constant-time digest checks, legacy `ABP_SERVER_TOKEN` compatibility, and restart-based staged rotation/revocation.
- Added unit coverage for active/revoked credential sets and a TLS end-to-end test using a secondary credential.
- Added parser-boundary tests for SOCKS5 UDP sizes, truncation, invalid domains, and unsupported address types.
- Added an end-to-end negative test proving that unallowlisted UDP destinations do not receive packets.
- Added cargo-fuzz harnesses for ABP frame decoding and SOCKS5 UDP parsing/encoding, plus bounded scheduled/PR campaigns.
- Added public-repository CodeQL Rust scanning, Dependency Review, and OpenSSF Scorecard workflows.
- Expanded weekly Dependabot coverage to Docker images and grouped Cargo/GitHub Actions updates.
- Added Linux ARM64 and macOS Intel release targets; added public artifact-provenance attestations.
- Added checksum-verifying Linux/macOS and Windows PowerShell installers for published release archives, with shell/PowerShell syntax checks in CI.
- Corrected the installation guide's SOCKS5 UDP ASSOCIATE behavior and expanded Persian security documentation.
- Added a process-level test suite that launches `abp-server`, `abp-client`, `abp-forward`, and `abp-socks` and proves real echo, TCP forward, SOCKS5 CONNECT, and UDP ASSOCIATE flows on Linux, Windows, and macOS.
- Added SOCKS5 UDP ASSOCIATE over the authenticated TLS 1.3/TCP connection, with per-datagram server-side IP:port allowlisting and server-side domain resolution.
- Added strict SOCKS5 UDP datagram parsing/encoding, FRAG rejection, packet-size validation, and end-to-end UDP echo coverage across the CI platform matrix.
- Removed the archived `rustls-pemfile` crate and migrated PEM certificate/private-key parsing to `rustls-pki-types`.
- Added `--version` and `-V` output to all four shipped CLI binaries.
- Added server deployment template and container packaging.
- Committed the generated Cargo.lock and declared Rust 1.88 as the MSRV required by the resolved dependency set.
- Enforced loopback-only binds for unauthenticated local proxy listeners.
- Preserved independent TCP half-close behavior in the framed relay and added end-to-end coverage.
- Added tag-triggered multi-platform pre-release packaging and SHA-256 checksums.
- Added bounded DNS hostname resolution for the server `--addr` option in all client binaries.

## 0.1.0-alpha.1 — experimental source baseline

- Added Rust workspace with abp-wire, abp-crypto, and abp-node crates.
- Added strict ABP frame parsing and encoding with bounded payload validation.
- Added an experimental ordered ChaCha20-Poly1305 record primitive.
- Added a runnable TLS 1.3 TCP server, authenticated CLI client, fixed-target TCP forwarder, and local SOCKS5 CONNECT proxy.
- Added bearer-token authentication, Data echo, Ping/Pong, Open/OpenOk, and Close messages.
- Added server-side literal IP:port allowlisting for TCP forwarding.
- Added local TLS/TCP end-to-end tests and cross-platform CI binary artifacts.
- Added bounded graceful server shutdown and stricter validation of authentication/open/close acknowledgements.
- Fixed SOCKS5 domain-error handling to consume the full request before replying, including Windows TCP reset behavior.
- No system-wide IP tunnel, TUN/TAP, graphical apps, or management plane is included.
