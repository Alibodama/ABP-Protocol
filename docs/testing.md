# Testing and validation

A passing CI run is evidence for the checks below only. It is not a security certification, a proof of production readiness, or an independent protocol audit.

## Local validation

Install Rust 1.88 or newer with `rustfmt` and `clippy`, then run from the repository root:

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace --bins --release
```

## Continuous integration

The CI workflow checks Ubuntu, Windows, and macOS. It performs formatting, Clippy with warnings denied, unit/integration/process tests, release builds, CLI `--version` and `--help` smoke tests, MSRV, dependency audit, Docker build and entry-point smoke tests, and installer syntax validation. Bash syntax is checked on the OS matrix; PowerShell parsing is checked on Windows.

The process-level suite starts the actual CLI executables and verifies authenticated echo, fixed-target TCP forwarding, SOCKS5 CONNECT, and SOCKS5 UDP ASSOCIATE. IPv6 integration tests may skip when the runner does not provide IPv6 loopback; a skip is not proof of IPv6 support on that runner.

## Security regression coverage

The automated tests cover:

- Invalid magic, protocol version, message type, flags, and frame lengths.
- Truncated frames, payload bounds, and trailing bytes.
- TLS certificate trust and peer-name validation.
- Invalid and incorrect bearer tokens, including secondary active credentials.
- Non-loopback bind rejection for unauthenticated local proxies.
- Exact server-side TCP destination allowlisting.
- SOCKS5 IPv4, IPv6, and domain datagram parsing.
- Reserved bytes, fragmentation, unsupported address types, zero ports, invalid UTF-8/whitespace domains, truncation, and maximum UDP datagram size.
- Process-level TCP and UDP round trips.
- Version output and help startup for all five shipped CLI programs.

## Coverage-guided fuzzing

The repository includes two `cargo-fuzz` targets:

1. `abp-frame` feeds arbitrary byte strings to the ABP fixed-header and frame decoders.
2. `socks5-udp` feeds arbitrary byte strings to the SOCKS5 UDP datagram parser and response encoder.

The [Fuzzing workflow](../.github/workflows/fuzz.yml) runs both targets for bounded 30-second campaigns on relevant pull requests and weekly. It can also be started manually from GitHub Actions. Run locally with a nightly toolchain and `cargo-fuzz`:

```bash
cd fuzz
cargo fuzz run abp-frame -- -max_total_time=30 -print_final_stats=1
cargo fuzz run socks5-udp -- -max_total_time=30 -print_final_stats=1
```

A workflow definition is not evidence that a fuzz campaign passed. Review the actual GitHub Actions result and preserve any minimized crash input as a regression test. These initial targets cover parser/codec boundaries; TLS/session-state fuzz harnesses and an independent security review remain future work.

## Supply-chain and static security automation

The public-repository workflows run CodeQL for Rust and OpenSSF Scorecard on pushes to `main` and weekly. The Dependency Review workflow is deliberately gated by the repository variable `DEPENDENCY_GRAPH_ENABLED=true`; first enable Dependency Graph in repository settings, then set that variable to activate it. The release workflow generates GitHub artifact attestations for each native package and the consolidated checksum manifest. These signals improve source and build traceability, but they do not certify protocol correctness or replace an independent audit.

## What passing tests do not prove

CI does not prove that a system-wide TUN/TAP data plane exists, that Android/Windows GUI/macOS Network Extension clients work, that the protocol is interoperable with an independent implementation, or that the software is free of vulnerabilities. The working SOCKS5 UDP profile carries datagrams inside TLS/TCP and therefore inherits TCP head-of-line blocking.
