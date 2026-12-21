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

The CI workflow runs the following gates. CodeQL, Dependency Review, and OpenSSF Scorecard are configured to run only when the repository is public. In this private repository those workflows are skipped, not passed.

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
| Installer syntax | Bash syntax on all OS runners; PowerShell parser check on Windows |
| CodeQL (public repositories) | Rust static security analysis using CodeQL's no-build mode |
| Dependency Review (public repositories) | Review newly introduced PR dependencies for known vulnerabilities |
| OpenSSF Scorecard (public repositories) | Automated supply-chain and repository security posture checks |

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
- Version output and startup help checks for every shipped CLI binary.

## Coverage-guided fuzzing

The repository now contains cargo-fuzz targets for:

1. ABP fixed-header and frame decoding in `abp-wire` (`abp-frame`).
2. SOCKS5 UDP datagram parsing and response encoding (`socks5-udp`).

The [Fuzzing workflow](../.github/workflows/fuzz.yml) runs both targets for a bounded 30-second campaign on relevant pull requests and weekly. It can also be started manually from the GitHub Actions tab. Run locally with a nightly Rust toolchain and cargo-fuzz:

```bash
cd fuzz
cargo fuzz run abp-frame -- -max_total_time=30 -print_final_stats=1
cargo fuzz run socks5-udp -- -max_total_time=30 -print_final_stats=1
```

A configured workflow is not evidence that a campaign passed. Review the actual workflow result and preserve minimized crash inputs as regression cases. The current fuzz targets cover parser/codec input boundaries; ABP session-state transitions and TLS-wrapped protocol handling still need dedicated harnesses. Fuzz campaigns are useful evidence but do not replace protocol analysis or an independent security audit.

## Public-repository security automation

After the repository is public, the CodeQL workflow scans Rust source using the supported no-build extraction mode. Dependency Review evaluates dependency changes in pull requests, and OpenSSF Scorecard publishes repository supply-chain findings. These checks are supplemental; a clean report is not a security audit.

## What passing tests do not prove

CI does not prove:
- A system-wide TUN/TAP VPN data plane exists.
- Android, Windows GUI, or macOS Network Extension clients work.
- Performance, latency, throughput, or battery claims.
- Resistance to all denial-of-service attacks.
- Protocol interoperability with an independent implementation.
- The absence of vulnerabilities or the completion of an independent security audit.
