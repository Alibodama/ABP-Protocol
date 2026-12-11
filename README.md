# ABP Protocol

**ALIBODAMA Protocol (ABP)** is an independent, open-source networking protocol project maintained by ALIBODAMA. The repository is an experimental pre-release, version 0.1.0-alpha.1. Its first runnable network milestone is an authenticated ABP/1 framed data exchange over TCP protected by TLS 1.3.

[فارسی](docs/fa-IR/README.md) · [Architecture](docs/architecture.md) · [Protocol draft](docs/protocol-spec.md) · [Installation](docs/installation.md) · [Security model](docs/security-model.md) · [Threat model](docs/threat-model.md) · [Roadmap](docs/roadmap.md)

## What works now

- Rust workspace with framing, crypto-foundation, and TCP-node crates.
- Strict 16-byte ABP frame header, message-type validation, reserved-bit validation, exact-length validation, and a hard 1 MiB payload ceiling.
- TCP server and command-line client.
- TLS 1.3 only, with normal certificate-chain and server-name verification by the client.
- Application-level bearer-token authentication inside the encrypted TLS session. Tokens must contain at least 32 bytes; the server keeps a SHA-256 digest and compares it in constant time.
- Data request/response, Ping/Pong, and Close frames.
- Bounded connection count, bounded TLS handshake time, frame timeouts, and graceful Ctrl+C listener shutdown.
- Automated formatting, Clippy, unit, integration, and release-build checks on Linux, Windows, and macOS.

The current server deliberately echoes data back to the authenticated client. This proves real encrypted ABP framing and client/server interoperability; it is **not yet an IP tunnel, VPN, proxy, TUN/TAP implementation, or internet gateway**.

## Workspace

- `abp-wire`: protocol frame codec and validation.
- `abp-crypto`: experimental ordered ChaCha20-Poly1305 record primitive. It is not currently wired into the TCP node; TLS 1.3 protects the working transport.
- `abp-node`: TLS 1.3 TCP server, client, authentication, and integration tests.

## Build

Install Rust stable with rustfmt and clippy, then run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

## Run a local test server

Create a self-signed certificate for localhost (OpenSSL required):

```bash
openssl req -x509 -newkey rsa:3072 -nodes \
  -keyout server.key.pem -out server.crt.pem -days 90 \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1"
```

Open a terminal for the server and provide a high-entropy token (do not commit or publish it):

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 127.0.0.1:8443 --cert server.crt.pem --key server.key.pem
```

In a second terminal, use the exact same token value and trust the server certificate:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-client -- \
  --addr 127.0.0.1:8443 --server-name localhost \
  --ca server.crt.pem --message "hello from ABP"
```

The client prints the echoed payload. For a deployed server, use a certificate issued by a CA the client trusts, use the certificate's DNS name as --server-name, and protect the private key and token with the operating system's secret-management facilities. Never disable certificate verification.

## Current limitations

- Only one TCP transport is implemented.
- The current Data behavior is echo, not packet forwarding, routing, DNS proxying, or a system-wide tunnel.
- The server uses a shared high-entropy bearer token; user identities, token rotation, revocation, and a management API do not yet exist.
- No Android VPNService app, Windows GUI, Linux desktop UI, macOS Network Extension client, or manager exists yet.
- The standalone ABP record primitive is experimental and not used by the working TLS-protected TCP path.
- The project has not undergone an independent security audit.

Do not use this alpha to protect production traffic or as a replacement for an audited VPN. See [SECURITY.md](SECURITY.md) and the [roadmap](docs/roadmap.md).

## License

Apache-2.0. See [LICENSE](LICENSE).
