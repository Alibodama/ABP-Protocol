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

## Start the server

Generate one random token (at least 32 bytes) and keep it private:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 127.0.0.1:8443 --cert server.crt.pem --key server.key.pem
```

## Connect the client

Set ABP_TOKEN to exactly the same random value in a separate terminal:

```bash
export ABP_TOKEN="paste-the-same-random-token-here"
cargo run --release -p abp-node --bin abp-client -- \
  --addr 127.0.0.1:8443 --server-name localhost \
  --ca server.crt.pem --message "hello from ABP"
```

The response should be the echoed input message. The client validates the server certificate against the CA file and verifies the requested DNS name. Do not add insecure certificate-verification bypasses.

## Linux service deployment

The server binary can be installed with `cargo install --path crates/abp-node --bin abp-server` after a reviewed release build. For production, run it under a dedicated unprivileged service account and a system service manager, supply credentials via root-readable environment files or an OS secret manager, restrict network exposure, and protect the certificate private key. A ready-made systemd unit is not included yet.

## Important limitation

This release is a TLS-protected message echo service. It does not yet create a TUN/TAP device, route packets, proxy arbitrary TCP/UDP connections, change DNS, or provide system-wide VPN functionality.
