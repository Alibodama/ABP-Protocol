# Build, run, and installation

## Prerequisites

- Rust stable with rustfmt and clippy.
- OpenSSL for generating a local test certificate (optional if you already have a trusted certificate).

## Install a published binary release

A tag-triggered workflow packages the five CLI programs for Linux x86_64 and ARM64, Windows x86_64, and macOS Intel and Apple Silicon. Each archive has a SHA-256 sidecar and a public build-provenance attestation. The Unix installer detects the native architecture and selects the matching Linux/macOS archive; the Windows PowerShell installer selects Windows x86_64. No binary release has been published yet, so these commands become usable after the first successful release tag. Pass the exact alpha tag when installing a prerelease.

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

The Unix installer defaults to `$HOME/.local/bin`; set `ABP_INSTALL_DIR` to override it. The Windows installer defaults to the current user's Programs directory and adds it to their PATH. Restart the terminal after installation. The binaries are command-line relay tools, not a system-wide VPN client.

## Build and test

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace --bins --release
```

## Local server certificate

For a local test, generate a test CA and a separate server certificate with a Subject Alternative Name:

```bash
openssl req -x509 -newkey rsa:3072 -nodes -keyout ca.key.pem \
  -out ca.crt.pem -days 365 -subj "/CN=ABP Test Root CA" \
  -addext "basicConstraints=critical,CA:TRUE" \
  -addext "keyUsage=critical,keyCertSign,cRLSign"

openssl req -new -newkey rsa:2048 -nodes -keyout server.key.pem \
  -out server.csr.pem -subj "/CN=localhost"

cat > server.ext <<'EOF'
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth
subjectAltName=DNS:localhost,IP:127.0.0.1
EOF

openssl x509 -req -in server.csr.pem -CA ca.crt.pem -CAkey ca.key.pem \
  -CAcreateserial -out server.crt.pem -days 90 -sha256 -extfile server.ext
```

For real deployments, use a certificate issued by a CA trusted by client devices.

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
  --ca ca.crt.pem --message "hello from ABP"
```

## Run a fixed-target TCP port forward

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

Connections to 127.0.0.1:18080 are forwarded to the selected target through the authenticated ABP connection. The target must exactly match one of the server's allowlist entries.

## Run a local SOCKS5 proxy

The server may allow multiple destinations as comma-separated literal IP:port entries:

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

Configure the application to use SOCKS5 at 127.0.0.1:1080. The listener supports unauthenticated CONNECT and UDP ASSOCIATE; BIND and UDP fragmentation (FRAG) are not implemented. UDP datagrams are encapsulated inside the authenticated TLS stream over TCP, so this is not raw UDP transport and it inherits TCP head-of-line blocking. The local listener has no password authentication and is restricted to loopback. For CONNECT, the client resolves domain names locally and the selected IP:port is checked against the server allowlist. For UDP ASSOCIATE, domain names are carried inside TLS and resolved by the server; the resolved IP:port must exactly match an entry in ABP_ALLOWED_TARGETS.

## Linux service deployment

The server binary can be installed with `cargo install --path crates/abp-node --bin abp-server` after a reviewed release build. For production, run it under a dedicated unprivileged service account and a system service manager, supply credentials via root-readable environment files or an OS secret manager, restrict network exposure, and protect the certificate private key. A hardened example systemd template is in [systemd/abp-server@.service](../systemd/abp-server@.service), with setup guidance in [systemd/README.md](../systemd/README.md). Review it for your distribution before deployment.

## Important limitation

This release provides allowlisted TCP forwarding and SOCKS5 CONNECT / UDP ASSOCIATE proxies, not a system-wide VPN. UDP datagrams are carried inside TLS/TCP; raw UDP transport, a TUN/TAP device, IP packet routing, and device-traffic interception are not implemented.

## Docker server

Build the server image:

```bash
docker build -t alibodama/abp-server:0.1.0-alpha.1 .
```

Run with a private environment configuration and mounted certificate/key files. Keep `ABP_SERVER_TOKEN` out of the image and source tree. See the Docker section in the root README for an invocation template.

The container image packages the server only. It does not provide a TUN device or system-wide VPN. Container-runtime hardening and resource limits remain the operator's responsibility.

## Configuration check

`abp-manager` validates a TOML file without starting the network service:

```bash
cargo run --release -p abp-node --bin abp-manager -- validate examples/server.example.toml
```

To expose counters, add `status_listen = "127.0.0.1:9090"` or pass `--status 127.0.0.1:9090` to `abp-server`, then:

```bash
abp-manager status --addr 127.0.0.1:9090
```

The status document must not be exposed beyond the local machine. The server rejects a non-loopback status address.
