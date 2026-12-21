# Testing and Validation

This document describes the checks that are currently automated. A passing CI run is evidence for these checks only; it is not a security certification or proof of production readiness.

## Local validation

Install Rust 1.88 or newer with `rustfmt` and `clippy`, then run from the repository root:

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace --bins --release
```

## Continuous integration

The CI workflow runs the following gates:

| Gate | Coverage |
|---|---|
| OS matrix | Ubuntu, Windows, and macOS |
| Formatting | Workspace-wide rustfmt check |
| Static linting | Clippy across workspace and all targets; warnings are errors |
| Tests | Unit, integration, and process-level tests |
| Release build | All shipped command-line binaries |
| CLI smoke test | `abp-server`, `abp-client`, `abp-forward`, and `abp-socks` help/startup paths |
| MSRV | Rust 1.88 workspace check |
| Dependency audit | Locked dependency vulnerability audit |
| Container | Docker image build and server entry-point smoke test |

The process-level suite starts the actual CLI executables and verifies authenticated echo, fixed-target TCP forwarding, SOCKS5 CONNECT, and SOCKS5 UDP ASSOCIATE flows. Platform-specific tests may skip IPv6 cases when the runner does not provide IPv6 loopback support; such a skip is reported in test output and is not evidence of IPv6 behavior on that runner.

## Security regression areas

The test suite includes regression coverage for:

- Invalid magic, version, message type, flags, and frame lengths.
- Payload limits and truncated frame data.
- TLS certificate trust and peer-name validation failures.
- Wrong bearer tokens and token length limits.
- Non-loopback bind rejection for local unauthenticated proxies.
- Exact server-side TCP destination allowlisting.
- SOCKS5 IPv4, IPv6, and domain datagram parsing.
- SOCKS5 reserved fields, fragmentation, unsupported address types, zero ports, truncation, and datagram size limits.
- UDP destination allowlist enforcement and upstream response source validation.
- Real process-level TCP and UDP round trips.

## Fuzzing status

Dedicated coverage-guided fuzz targets and long-running fuzz campaigns are not yet configured. Deterministic malformed-input regression tests are useful but are not a substitute for fuzzing. Before a stable release, add fuzz targets for:

1. ABP fixed-header and frame decoding in `abp-wire`.
2. SOCKS5 UDP datagram parsing and encoding.
3. ABP message/state transitions in the server.
4. TLS-wrapped protocol handling under bounded memory and timeouts.

Record corpus provenance, seed cases, fuzz duration, crashes, and minimized regression cases. Do not describe ABP as fuzz-tested until those campaigns have actually been run and their results recorded.

## What passing tests do not prove

CI does not prove:
- A system-wide TUN/TAP VPN data plane exists.
- Android, Windows GUI, or macOS Network Extension clients work.
- Performance, latency, throughput, or battery claims.
- Resistance to all denial-of-service attacks.
- Protocol interoperability with an independent implementation.
- The absence of vulnerabilities or the completion of an independent security audit.
