# ABP Protocol

**ALIBODAMA Protocol (ABP)** is an independent, open-source networking protocol project maintained by ALIBODAMA. The repository is an experimental pre-release, version 0.1.0-alpha.1. Its first working data-plane milestone is a TLS 1.3 protected ABP/1 TCP port forward with explicit server-side destination allowlisting.

[فارسی](docs/fa-IR/README.md) · [Architecture](docs/architecture.md) · [Protocol draft](docs/protocol-spec.md) · [Installation](docs/installation.md) · [Security model](docs/security-model.md) · [Threat model](docs/threat-model.md) · [Roadmap](docs/roadmap.md)

## What works now

- Rust workspace with framing, crypto-foundation, and TCP-node crates.
- Strict 16-byte ABP frame header, message-type validation, reserved-bit validation, exact-length validation, and a hard 1 MiB payload ceiling.
- TCP server, command-line echo client, and local TCP forwarder.
- TLS 1.3 only, with normal certificate-chain and server-name verification by the client.
- Application-level bearer-token authentication inside the encrypted TLS session. Tokens must contain at least 32 bytes; the server keeps a SHA-256 digest and compares it in constant time.
- Data echo, Ping/Pong, Open/OpenOk, and Close frames.
- TCP byte-stream forwarding to literal IP:port destinations explicitly allowlisted by the server administrator.
- Bounded connection count, bounded TLS handshake time, frame timeouts, and graceful Ctrl+C listener shutdown.
- Automated formatting, Clippy, unit, integration, and release-build checks on Linux, Windows, and macOS.

The forwarder is a per-port TCP relay, not a system-wide VPN. It does not create TUN/TAP interfaces, intercept device traffic, route IP packets, proxy arbitrary UDP, or provide a DNS service.

## Workspace

- `abp-wire`: protocol frame codec and validation.
- `abp-crypto`: experimental ordered ChaCha20-Poly1305 record primitive. It is not currently wired into the TCP node; TLS 1.3 protects the working transport.
- `abp-node`: TLS 1.3 TCP server, echo client, local TCP forwarder, authentication, and integration tests.

## Build

Install Rust stable with rustfmt and clippy, then run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

## Run a local echo test server

Create a self-signed certificate for localhost (OpenSSL required):

```bash
openssl req -x509 -newkey rsa:3072 -nodes \
  -keyout server.key.pem -out server.crt.pem -days 90 \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1"
```

In one terminal, generate a high-entropy token and start the server:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 127.0.0.1:8443 --cert server.crt.pem --key server.key.pem
```

In a second terminal, use the exact same token and trust the server certificate:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-client -- \
  --addr 127.0.0.1:8443 --server-name localhost \
  --ca server.crt.pem --message "hello from ABP"
```

The client prints the echoed payload.

## Run an allowlisted TCP forward

The server administrator must explicitly allow each remote destination as a literal IP:port. The following is a template; replace TARGET_IP:PORT with the real destination before starting the server:

```bash
export ABP_ALLOWED_TARGETS="TARGET_IP:PORT"
```

Start the server as above. On the client machine, use the same ABP_TOKEN and run:

```bash
cargo run --release -p abp-node --bin abp-forward -- \
  --local 127.0.0.1:18080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem \
  --remote TARGET_IP:PORT
```

Applications on that machine can connect to 127.0.0.1:18080; their TCP bytes are forwarded through the authenticated ABP connection to the single configured destination. The destination must exactly match an entry in ABP_ALLOWED_TARGETS on the server. Multiple destinations may be listed as comma-separated IP:port entries, but this CLI forwarder selects only one target per listener.

For a deployed server, use a certificate issued by a CA the client trusts, use the certificate's DNS name as --server-name, and protect the private key and token with OS secret-management facilities. Never disable certificate verification.

## Current limitations

- Only TCP is implemented; UDP and QUIC are not.
- The forwarder is a fixed-target local TCP port forward, not a SOCKS proxy or system-wide IP tunnel.
- The server uses a shared high-entropy bearer token; user identities, token rotation, revocation, and a management API do not yet exist.
- No Android VPNService app, Windows GUI, Linux TUN client, macOS Network Extension client, or manager exists yet.
- The standalone ABP record primitive is experimental and not used by the working TLS-protected TCP path.
- The project has not undergone an independent security audit.

Do not use this alpha as a production VPN. See [SECURITY.md](SECURITY.md) and the [roadmap](docs/roadmap.md).

## License

Apache-2.0. See [LICENSE](LICENSE).
