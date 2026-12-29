# Changelog

All notable changes to ABP are recorded here.

## 0.1.0-alpha.2

- Added `abp-config` TOML validation for server and client files. Token fields and unknown keys are rejected.
- Added optional loopback `/status` and `/health` diagnostics on `abp-server`. Responses contain counters only.
- Added the `abp-manager` command for `validate` and `status`.
- Added session counters for accepted connections, authentication failures, active sessions, frames, and data-payload bytes.
- Added a reproducible in-process framing microbenchmark and recorded one measured run in `docs/benchmarks.md`.
- Documented Linux, Windows, and macOS command-line client status, and recorded that Android VPNService is not implemented.
- No graphical client, TUN device, or Android APK is included.

## 0.1.0-alpha.1 — experimental source baseline

- Added Rust workspace with abp-wire, abp-crypto, and abp-node crates.
- Added strict ABP frame parsing and encoding with bounded payload validation.
- Added an experimental ordered ChaCha20-Poly1305 record primitive.
- Added a runnable TLS 1.3 TCP server, authenticated CLI client, fixed-target TCP forwarder, and local SOCKS5 CONNECT/UDP ASSOCIATE proxy.
- Added bearer-token authentication, Data echo, Ping/Pong, Open/OpenOk, and Close messages.
- Added server-side literal IP:port allowlisting for TCP forwarding.
- Added local TLS/TCP end-to-end tests, SOCKS5 parser/integration tests, and cross-platform CI binary artifacts.
- Added bounded graceful server shutdown and stricter validation of authentication/open/close acknowledgements.
- Fixed SOCKS5 domain-error handling to consume the full request before replying, including Windows TCP reset behavior.
- No system-wide IP tunnel, TUN/TAP, graphical apps, or management plane is included.

## Unreleased

- Added CodeQL Rust analysis, Dependency Review, and OpenSSF Scorecard workflows for the public repository.
- Expanded Dependabot to group Cargo/GitHub Actions updates and monitor the Docker ecosystem.
- Added native Linux ARM64, macOS Apple Silicon, and macOS Intel release builds alongside Linux/Windows x86-64.
- Added GitHub artifact attestations for release archives and the consolidated checksum manifest.
- Updated the Unix installer to select architecture-specific Linux/macOS packages and expanded maintainer/release documentation.


- Added coverage-guided fuzz targets and a bounded GitHub Actions fuzz workflow for ABP framing and SOCKS5 UDP parsing/encoding.
- Expanded SOCKS5 UDP regression tests for boundary lengths, truncated prefixes, invalid domains, unsupported address types, oversized responses, and an end-to-end unallowlisted-destination check.
- Documented CI validation coverage and remaining security review gates.


- Added checksum-verifying Linux/macOS and Windows installers for published CLI release archives.
- Added Bash syntax and Windows PowerShell parser checks for release installers to cross-platform CI.
- Added `--version` and `-V` support to all five command-line binaries.

- Added support for 1–256 active bearer-token digests with constant-time comparisons and restart-based token rotation/revocation; legacy single-token configuration remains compatible.
- Added an end-to-end TLS test that authenticates using a secondary active credential and unit tests for credential-set rotation/revocation.

- Added a process-level test suite that launches `abp-server`, `abp-client`, `abp-forward`, and `abp-socks` and proves real echo, TCP forward, SOCKS5 CONNECT, and UDP ASSOCIATE flows on Linux, Windows, and macOS.
- Added SOCKS5 UDP ASSOCIATE over the authenticated TLS 1.3/TCP connection, with per-datagram server-side IP:port allowlisting and server-side domain resolution.
- Added strict SOCKS5 UDP datagram parsing/encoding, FRAG rejection, packet-size validation, and end-to-end UDP echo coverage across the CI platform matrix.
- Removed the archived `rustls-pemfile` crate and migrated PEM certificate/private-key parsing to `rustls-pki-types`.

- Added a real TLS 1.3 TCP node with token authentication, echo client, allowlisted TCP forwarding, and SOCKS5 CONNECT client.
- Added server deployment template and container packaging.
- Committed the generated Cargo.lock and declared Rust 1.88 as the MSRV required by the resolved dependency set.
- Enforced loopback-only binds for unauthenticated local proxy listeners.
- Preserved independent TCP half-close behavior in the framed relay and added end-to-end coverage.
- Added tag-triggered multi-platform pre-release packaging and SHA-256 checksums.
- Migrated PEM parsing from archived `rustls-pemfile` to the maintained `rustls-pki-types` PEM APIs.
- Added bounded DNS hostname resolution for the server `--addr` option in all client binaries.
