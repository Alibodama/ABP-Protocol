# Build, run, and installation

## Prerequisites

For a prebuilt release, use the platform installer below; Rust is not required. For a source build, install Rust 1.88 or newer with rustfmt and clippy. OpenSSL is only needed to generate a local test certificate.

## Install a prebuilt release

The release workflow publishes native binaries for Linux x86-64/ARM64, Windows x86-64, and macOS Intel/Apple Silicon. Each archive includes `abp-server`, `abp-client`, `abp-forward`, and `abp-socks`, plus the README, security policy, and license. Installers verify the published SHA-256 sidecar before copying files.

On Linux or macOS, download the installer and run it as your normal user:

```bash
curl -fsSLo abp-install.sh https://raw.githubusercontent.com/Alibodama/ABP-Protocol/main/scripts/install.sh
chmod +x abp-install.sh
./abp-install.sh v0.1.0-alpha.2
```

On Windows PowerShell:

```powershell
Invoke-WebRequest `
  -Uri https://raw.githubusercontent.com/Alibodama/ABP-Protocol/main/scripts/install.ps1 `
  -OutFile .\install-abp.ps1
powershell -ExecutionPolicy Bypass -File .\install-abp.ps1 -Version v0.1.0-alpha.2
```

Replace the example tag with a published release tag. The repository does not yet have a published binary release; pushing a reviewed `v*` tag starts the release workflow. Use the source-build instructions below until the first release is published. The installers do not request administrator/root privileges and do not configure credentials or start a server automatically.

## Install the current source directly from GitHub

After the repository is public, Rust users can install all four command-line binaries without downloading a release archive:

```bash
cargo install --locked --git https://github.com/Alibodama/ABP-Protocol.git --branch main abp-node --bins
```

The repository is currently private, so this command is not available to unauthenticated users yet. While working from a local clone, use:

```bash
cargo install --locked --path crates/abp-node --bins
```

## Install from source

To compile and install all CLI binaries into Cargo's user bin directory. Check the installed version with `abp-server --version` (the other three binaries expose the same flag):

```bash
cargo install --locked --path crates/abp-node --bins
```

Make sure `$HOME/.cargo/bin` (Linux/macOS) or `%USERPROFILE%\.cargo\bin` (Windows) is on PATH. Verify the binaries with `abp-server --version`, `abp-client --version`, `abp-forward --version`, or `abp-socks --version`.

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
export ABP_SERVER_TOKENS="$(openssl rand -hex 32),$(openssl rand -hex 32)"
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
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"  # or use ABP_SERVER_TOKENS for staged rotation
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

Set the application proxy to SOCKS5 at 127.0.0.1:1080. The listener supports no-authentication CONNECT and UDP ASSOCIATE; BIND and SOCKS5 UDP fragmentation are not supported. The local listener has no password authentication and rejects non-loopback binds. TCP CONNECT domain names are resolved by the client and the selected IP:port is checked against ABP_ALLOWED_TARGETS. For UDP ASSOCIATE, complete SOCKS5 UDP datagrams are carried inside the authenticated TLS/TCP stream; domain names are resolved by the server and each datagram's destination is checked against the same exact IP:port allowlist. This is not raw UDP and inherits TCP head-of-line blocking.

## Linux service deployment

The server binary can be installed with `cargo install --path crates/abp-node --bin abp-server` after a reviewed release build. For production, run it under a dedicated unprivileged service account and a system service manager, supply credentials via root-readable environment files or an OS secret manager, restrict network exposure, and protect the certificate private key. A hardened example systemd template is in [systemd/abp-server@.service](../systemd/abp-server@.service), with setup guidance in [systemd/README.md](../systemd/README.md). Review it for your distribution before deployment.

## Important limitation

This release provides allowlisted TCP forwarding and a local SOCKS5 proxy with CONNECT and UDP ASSOCIATE, not a system-wide VPN. It does not create a TUN/TAP device, route IP packets, or intercept all device traffic. UDP is encapsulated over TLS/TCP and is not a raw UDP tunnel.

## Docker server

Build the server image:

```bash
docker build -t alibodama/abp-server:0.1.0-alpha.1 .
```

Run with a private environment configuration and mounted certificate/key files. Keep `ABP_SERVER_TOKEN` and `ABP_SERVER_TOKENS` out of the image and source tree. See the Docker section in the root README for an invocation template.

The container image packages the server only. It does not provide a TUN device or system-wide VPN. Container-runtime hardening and resource limits remain the operator's responsibility.
