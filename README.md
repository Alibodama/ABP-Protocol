<!-- ALIBODAMA_PROJECT_PREVIEW -->
<div align="center">
  <img src="https://raw.githubusercontent.com/Alibodama/Alibodama/main/assets/projects/abp-protocol.svg" width="100%" alt="ABP Protocol — ALIBODAMA project preview" />
</div>

<div align="center">
  <a href="https://github.com/Alibodama"><img src="https://raw.githubusercontent.com/Alibodama/Alibodama/main/assets/repository-banner.svg" alt="ALIBODAMA Open Source" width="100%" /></a>
</div>

# ABP Protocol

[![CI](https://github.com/Alibodama/ABP-Protocol/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Alibodama/ABP-Protocol/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange?logo=rust)](https://www.rust-lang.org/) [![CodeQL](https://github.com/Alibodama/ABP-Protocol/actions/workflows/codeql.yml/badge.svg)](https://github.com/Alibodama/ABP-Protocol/actions/workflows/codeql.yml)

**ALIBODAMA Protocol (ABP)** is an experimental, independently designed application-layer networking protocol project licensed under Apache-2.0 and maintained by ALIBODAMA. The repository is an experimental pre-release, version 0.1.0-alpha.2. Its current working data plane is a TLS 1.3 protected ABP/1 TCP relay with explicit server-side destination allowlisting, exposed through either a fixed-target local forwarder or a local SOCKS5 CONNECT/UDP ASSOCIATE proxy.

[فارسی](docs/fa-IR/README.md) · [Architecture](docs/architecture.md) · [Protocol draft](docs/protocol-spec.md) · [Installation](docs/installation.md) · [Operations](docs/operations.md) · [Testing](docs/testing.md) · [Release process](docs/release-process.md) · [Maintainer checklist](docs/github-launch-checklist.md) · [Security model](docs/security-model.md) · [Threat model](docs/threat-model.md) · [Roadmap](docs/roadmap.md)

## What works now

- Rust workspace with framing, crypto-foundation, and TCP-node crates.
- Strict 16-byte ABP frame header, message-type validation, reserved-bit validation, exact-length validation, and a hard 1 MiB payload ceiling.
- TLS 1.3 TCP server, command-line echo client, fixed-target local TCP forwarder, and local SOCKS5 CONNECT/UDP ASSOCIATE proxy.
- TLS 1.3 only, with normal certificate-chain and server-name verification by the client. Server endpoints in `--addr` accept either an IP literal or a DNS hostname with a port; DNS resolution is time-bounded.
- Application-level bearer-token authentication inside the encrypted TLS session. Tokens must contain at least 32 bytes; the server keeps a SHA-256 digest and compares it in constant time.
- Data echo, Ping/Pong, Open/OpenOk, and Close frames.
- TCP byte-stream forwarding to literal IP:port destinations explicitly allowlisted by the server administrator.
- SOCKS5 no-authentication CONNECT and UDP ASSOCIATE support. UDP datagrams (including domain-name destinations) are carried inside the authenticated TLS stream; the server resolves domain names and enforces its exact IP:port allowlist.
- Bounded connection count, bounded TLS handshake time, frame timeouts, and graceful Ctrl+C listener shutdown.
- Automated formatting, Clippy, unit tests, protocol integration tests, and process-level tests that launch the CLI binaries and verify real TCP and UDP traffic on Linux, Windows, and macOS.
- TOML configuration validation that rejects embedded tokens and non-loopback local or status listeners.
- Optional loopback HTTP status listener (`/status`, `/health`) that exposes counters only.
- `abp-manager validate` and `abp-manager status` for configuration checks and diagnostics.
- All five CLI binaries expose `--version` and `-V` without requiring runtime configuration.
- An in-process framing microbenchmark. See [docs/benchmarks.md](docs/benchmarks.md). Measured numbers are codec timings, not network throughput.
- Cross-platform dependency audit, minimum-Rust-version check, release builds, CLI startup smoke tests, and Docker image smoke test.

The fixed-target forwarder provides TCP forwarding. SOCKS5 supports TCP CONNECT and UDP ASSOCIATE (UDP datagrams are carried inside TLS/TCP), but neither is a system-wide VPN. They do not create TUN/TAP interfaces, intercept device traffic, route IP packets, or provide a raw IP/UDP tunnel. Neither local listener has client authentication; the binaries now reject non-loopback bind addresses. Keep them on 127.0.0.1 or [::1].

## Workspace

- `abp-wire`: protocol frame codec and validation.
- `abp-crypto`: experimental ordered ChaCha20-Poly1305 record primitive. It is not currently wired into the TCP node; TLS 1.3 protects the working transport.
- `abp-node`: TLS 1.3 TCP server, echo client, fixed-target forwarder, SOCKS5 CONNECT/UDP ASSOCIATE proxy, authentication, and process-level integration tests for the shipped binaries.

## Install a published binary release

The release workflow packages the five command-line binaries for Linux x86_64/ARM64, Windows x86_64, and macOS Intel/Apple Silicon. Each package includes a SHA-256 sidecar and a public build-provenance attestation. The installers select the native Linux/macOS package and verify its checksum before copying any binaries.

No binary release has been published yet. After a version tag has completed the release workflow, download the installer from the repository and run it. For an alpha/prerelease tag, pass the exact tag (for example `v0.1.0-alpha.3`); `latest` selects GitHub's latest non-prerelease release.

Linux/macOS:

```bash
curl --fail --location --output install.sh https://raw.githubusercontent.com/Alibodama/ABP-Protocol/main/scripts/install.sh
bash install.sh v0.1.0-alpha.3
```

Windows PowerShell:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/Alibodama/ABP-Protocol/main/scripts/install.ps1 -OutFile .\\install.ps1
powershell -ExecutionPolicy Bypass -File .\\install.ps1 -Version v0.1.0-alpha.3
```

The Unix installer defaults to `$HOME/.local/bin` (override with `ABP_INSTALL_DIR`). The Windows installer defaults to `%LOCALAPPDATA%\\Programs\\ABP\\bin` and adds that directory to the current user's PATH. Restart the terminal after installation. These packages are command-line relay tools; they do not install a system-wide VPN client or TUN/TAP driver.

## Build

Install Rust 1.88 or newer with rustfmt and clippy, then run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

## Run a local echo test server

Create a test CA and a server certificate signed by it (OpenSSL required). For real deployments, use a certificate from a trusted public CA.

```bash
openssl req -x509 -newkey rsa:3072 -nodes \
  -keyout ca.key.pem -out ca.crt.pem -days 365 \
  -subj "/CN=ABP Test Root CA" \
  -addext "basicConstraints=critical,CA:TRUE" \
  -addext "keyUsage=critical,keyCertSign,cRLSign"

openssl req -new -newkey rsa:2048 -nodes \
  -keyout server.key.pem -out server.csr.pem -subj "/CN=localhost"

cat > server.ext <<'EOF'
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth
subjectAltName=DNS:localhost,IP:127.0.0.1
EOF

openssl x509 -req -in server.csr.pem -CA ca.crt.pem -CAkey ca.key.pem \
  -CAcreateserial -out server.crt.pem -days 90 -sha256 -extfile server.ext
```

In one terminal, generate a high-entropy token and start the server:

```bash
export ABP_SERVER_TOKENS="$(openssl rand -hex 32),$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 127.0.0.1:8443 --cert server.crt.pem --key server.key.pem
```

In a second terminal, use the exact same token and trust the test CA certificate:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-client -- \
  --addr 127.0.0.1:8443 --server-name localhost \
  --ca ca.crt.pem --message "hello from ABP"
```

The client prints the echoed payload.

## Run an allowlisted TCP forward

The server administrator must explicitly allow each remote destination as a literal IP:port. The following is a template; replace TARGET_IP:PORT with the real destination before starting the server:

```bash
export ABP_ALLOWED_TARGETS="TARGET_IP:PORT"
```

On the client machine, use the same ABP_TOKEN and run:

```bash
cargo run --release -p abp-node --bin abp-forward -- \
  --local 127.0.0.1:18080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem \
  --remote TARGET_IP:PORT
```

Applications on that machine can connect to 127.0.0.1:18080; their TCP bytes are forwarded through the authenticated ABP connection to the single configured destination. The destination must exactly match an entry in ABP_ALLOWED_TARGETS on the server.

## Run a local SOCKS5 proxy

The server administrator may allow several destination IP:port entries, comma-separated:

```bash
export ABP_ALLOWED_TARGETS="203.0.113.25:443,198.51.100.10:80"
```

On the client machine:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-socks -- \
  --local 127.0.0.1:1080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem
```

Configure an application to use SOCKS5 at 127.0.0.1 port 1080. SOCKS5 CONNECT and UDP ASSOCIATE are supported; BIND and SOCKS5 UDP fragmentation (FRAG) are not. UDP packets are encapsulated in the authenticated TLS connection, so the server does not expose a separate UDP listener. The local SOCKS5 listener uses no local password authentication and refuses non-loopback bind addresses. The fixed-target forwarder has the same loopback-only rule. For TCP CONNECT, domain names are resolved by the client before the Open request. For UDP ASSOCIATE, domain names are sent inside TLS and resolved by the server; at least one resulting IP:port must exactly match the server allowlist. Each UDP destination is checked independently.

For a deployed server, use a certificate issued by a CA the client trusts, use the certificate's DNS name as --server-name, and protect the private key and token with OS secret-management facilities. Never disable certificate verification.

## Run the server in Docker

The repository includes a multi-stage Dockerfile for the ABP server (not a VPN client). Build it with:

```bash
docker build -t alibodama/abp-server:0.1.0-alpha.1 .
```

Provide the server token and certificate files at runtime; do not bake secrets into the image:

```bash
docker run --rm --name abp-server --user "$(id -u):$(id -g)" -p 8443:8443 \
  --env ABP_SERVER_TOKENS \
  --env ABP_ALLOWED_TARGETS \
  --mount type=bind,src="$PWD/server.crt.pem",dst=/run/abp/server.crt.pem,readonly \
  --mount type=bind,src="$PWD/server.key.pem",dst=/run/abp/server.key.pem,readonly \
  alibodama/abp-server:0.1.0-alpha.1 \
  --listen 0.0.0.0:8443 --cert /run/abp/server.crt.pem --key /run/abp/server.key.pem
```

Set `ABP_SERVER_TOKENS` in the invoking environment (for example from a secrets manager) to 1–256 comma-separated high-entropy tokens; the legacy `ABP_SERVER_TOKEN` remains supported for a single token. Every token must contain 32–512 bytes. All active tokens share the same destination allowlist. Empty allowlists permit authentication and echo tests but no remote TCP forwarding. Review container resource limits and network exposure before deployment. The Dockerfile has not been validated on every container runtime.

## Linux service deployment

A hardened example systemd template and setup guide are available in [systemd/](systemd/README.md). The [Operations Guide](docs/operations.md) covers secrets, firewall boundaries, allowlist management, upgrades, troubleshooting, and incident response. Review the service account, certificate permissions, environment file, and destination allowlist on the target host before enabling it.

## Current limitations

- TCP forwarding and SOCKS5 UDP ASSOCIATE are implemented. UDP is carried reliably inside the TLS/TCP connection; QUIC is not implemented.
- The forwarder and SOCKS5 local listeners do not authenticate local applications and are hard-restricted to loopback. SOCKS5 supports unauthenticated CONNECT and UDP ASSOCIATE; BIND and UDP fragmentation are not supported.
- Neither the forwarder nor SOCKS5 proxy is a system-wide IP tunnel or VPN.
- The server accepts 1–256 active bearer tokens through `ABP_SERVER_TOKENS` (comma-separated); `ABP_SERVER_TOKEN` remains supported for one token. The server stores only SHA-256 digests and compares every configured digest in constant time. Operators can rotate/revoke a token by replacing the configured set and restarting the server. There are still no individual user identities, per-token destination policies, live revocation API, or management API.
- No Android VPNService app, Windows GUI, Linux TUN client, or macOS Network Extension exists yet. The Rust command-line binaries, including `abp-manager`, do build for Windows and macOS. Platform notes are in `clients/`.
- The standalone ABP record primitive is experimental and not used by the working TLS-protected TCP path.
- `abp-manager` does not create users, rotate tokens, or edit a running server. It validates files and reads loopback counters.
- The project has not undergone an independent security audit.

Do not use this alpha as a production VPN. See [SECURITY.md](SECURITY.md) and the [roadmap](docs/roadmap.md).

Pre-release binary packages are produced by the tag-triggered [release workflow](.github/workflows/release.yml). No stable release is published until the documented 1.0 acceptance gates pass.

## License

Apache-2.0. See [LICENSE](LICENSE).

---

<div align="center">
  <a href="https://github.com/Alibodama"><img src="https://img.shields.io/badge/ALIBODAMA-Developer%20Portfolio-15243B?style=for-the-badge&logo=github&logoColor=white" alt="ALIBODAMA Developer Portfolio" /></a>
  <br/><br/>
  <a href="https://github.com/Alibodama">GitHub Profile</a> · <a href="https://www.youtube.com/@alibodama">YouTube</a> · <a href="https://t.me/alibodama">Telegram</a>
  <br/>
  <sub>Part of the ALIBODAMA GitHub workspace. Existing project credits, upstream notices, and license terms remain applicable.</sub>
</div>
