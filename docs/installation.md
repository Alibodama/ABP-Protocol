# Build, run, and installation

## Prerequisites

- Rust stable with rustfmt and clippy.
- OpenSSL for generating a local test certificate (optional if you already have a trusted certificate).

## Build and test

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

## Local server certificate

Generate a certificate with a Subject Alternative Name for localhost:

```bash
openssl req -x509 -newkey rsa:3072 -nodes \
  -keyout server.key.pem -out server.crt.pem -days 90 \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1"
```

## Start an echo server

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 127.0.0.1:8443 --cert server.crt.pem --key server.key.pem
```

In another terminal, set ABP_TOKEN to the same value and run the echo client:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-client -- \
  --addr 127.0.0.1:8443 --server-name localhost \
  --ca server.crt.pem --message "hello from ABP"
```

## Run a TCP port forward

The server administrator must explicitly allow each remote destination. Use literal IP:port values only; hostnames are not accepted. On the server:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
export ABP_ALLOWED_TARGETS="REPLACE_WITH_TARGET_IP:PORT"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem
```

On the client machine, set ABP_TOKEN to the same token and start a local listener:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-forward -- \
  --local 127.0.0.1:18080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem \
  --remote REPLACE_WITH_TARGET_IP:PORT
```

Connections to 127.0.0.1:18080 are forwarded to the selected target through the authenticated ABP connection. The target must exactly match one of the server's allowlist entries. Multiple server targets may be comma-separated, but one forwarder process uses one remote target.

## Linux service deployment

The server binary can be installed with `cargo install --path crates/abp-node --bin abp-server` after a reviewed release build. For production, run it under a dedicated unprivileged service account and a system service manager, supply credentials via root-readable environment files or an OS secret manager, restrict network exposure, and protect the certificate private key. A ready-made systemd unit is not included yet.

## Important limitation

This release provides an allowlisted TCP port forward, not a system-wide VPN. It does not create a TUN/TAP device, route IP packets, intercept device traffic, proxy arbitrary UDP, or provide a DNS service.
