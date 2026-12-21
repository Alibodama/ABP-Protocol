# Operations Guide

This guide describes the operational boundary of the current ABP alpha. It is not a production deployment certification. Read the [Security Model](security-model.md), [Threat Model](threat-model.md), and [Protocol Specification](protocol-spec.md) before exposing a server to a network.

## 1. What you are deploying

The current server is an authenticated TLS 1.3/TCP endpoint for ABP/1. It supports echo diagnostics, administrator-allowlisted TCP forwarding, and SOCKS5 UDP ASSOCIATE with UDP datagrams encapsulated inside TLS/TCP.

It is not a system-wide VPN. It does not install a network interface, route all device traffic, provide a DNS tunnel, or implement a raw UDP/QUIC transport. The local clients are command-line tools; there is no Android app, desktop GUI, or management panel in this release.

## 2. Secrets and certificates

Generate a 256-bit random token using a cryptographically secure generator:

```bash
openssl rand -hex 32
```

The resulting 64-character hexadecimal value is suitable for the current 32–512-byte token validation. The server accepts up to 256 active tokens through `ABP_SERVER_TOKENS`, separated by commas; `ABP_SERVER_TOKEN` remains available for a single-token deployment. Store them in a root-controlled secret file or secret manager and distribute each token only to its intended operator through a secure channel.

Do not:
- Put a real token in Git, issue reports, screenshots, chat logs, or shell command arguments.
- Reuse a human password or a token from another service.
- Bake private keys or tokens into a Docker image.
- Disable TLS certificate or hostname verification to work around certificate errors.

The TLS certificate must contain the DNS name clients pass to `--server-name` in its Subject Alternative Name extension. Include the required intermediate certificates in the server certificate chain. Clients should use a CA bundle that validates that chain.

## 3. Destination allowlist and firewall

`ABP_ALLOWED_TARGETS` is a comma-separated list of literal IP:port socket addresses. Examples below are documentation-only addresses; replace them with destinations you administer:

```bash
ABP_ALLOWED_TARGETS="203.0.113.25:443,198.51.100.10:80"
```

IPv6 entries must use bracketed socket-address notation, for example `[2001:db8::10]:443`.

The server checks TCP forwarding requests against an exact allowlist entry. For SOCKS5 UDP ASSOCIATE, the server resolves domain-name destinations and checks the resulting IP:port for each datagram. Keep the list as small as possible and review it whenever application requirements change.

The allowlist does not configure the operating-system firewall. Apply independent firewall rules:
- Permit inbound TCP to the ABP listener only from intended client networks where practical.
- Restrict server egress to the approved destination networks and ports.
- Do not assume that an empty allowlist is a substitute for firewall policy.

## 4. Credential rotation and revocation

The server accepts 1–256 active bearer tokens. Each token is checked against a stored SHA-256 digest using constant-time comparison; the plaintext token is not retained in server state. `ABP_SERVER_TOKENS` is a comma-separated list. The legacy `ABP_SERVER_TOKEN` variable remains supported when the plural variable is absent.

For a planned rotation, add a newly generated token while keeping the old token active, deploy/restart the server, update the intended client, then remove the old token and restart again. To revoke a lost token, remove only that token from the configured list and restart the service. This is restart-based revocation, not an online management API. All active tokens still share the same destination allowlist and permissions; per-user identities, quotas, and token-specific policy are not implemented. Never place commas inside a token.

## 5. Process and host hardening

- Run `abp-server` as a dedicated unprivileged account.
- Protect the server private key and token file with restrictive ownership and permissions.
- Keep the operating system, Rust toolchain used for builds, and deployment host patched.
- Configure firewall rules and upstream network policy independently of ABP.
- Set container CPU, memory, process, and network limits when using Docker.
- Back up deployment configuration securely; do not include secrets in ordinary backups or support bundles.
- Review service logs for connection failures and unexpected access patterns. Do not add logging of tokens, private keys, or payload contents.

The sample systemd unit is a starting point, not a guarantee of hardening across every distribution. Review its user, environment file, certificate access, sandboxing, and restart policy on the target operating system.

## 6. Monitoring and known gaps

The current alpha has bounded connection counts and timeouts, but it does not provide:
- Per-source-IP rate limiting or per-user quotas.
- User/device inventory, session revocation, or an administrative API.
- A metrics endpoint, audit event pipeline, or alerting integration.
- Automatic certificate renewal or live token rotation; credential changes require a controlled restart.
- Protection against all volumetric or distributed denial-of-service attacks.

Monitor the host using your normal operating-system and network observability stack. Keep monitoring outside the ABP process until a reviewed management/telemetry design is implemented.

## 7. Troubleshooting

| Symptom | Checks |
|---|---|
| TLS certificate error | Confirm the CA bundle, certificate chain, certificate validity, and exact `--server-name` match. Do not disable verification. |
| Authentication failed | Confirm the client token appears exactly in `ABP_SERVER_TOKENS` (or matches `ABP_SERVER_TOKEN`), is 32–512 bytes, and has no surrounding whitespace. |
| Target not allowed | Confirm the exact literal IP:port appears in `ABP_ALLOWED_TARGETS`; DNS names are not valid allowlist entries. |
| TCP destination unavailable | Check server egress firewall, upstream service health, routing, and the target-connect timeout. |
| UDP applications feel slow | UDP ASSOCIATE uses TLS/TCP encapsulation and inherits TCP head-of-line blocking; it is not raw UDP. |
| Local proxy refuses to bind | Use a loopback address such as `127.0.0.1` or `[::1]`; unauthenticated local listeners reject LAN/public binds. |

## 8. Upgrade and release discipline

Build from a reviewed commit and keep `Cargo.lock` committed. Before deploying a new build, run:

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace --bins --release
```

For a tagged release, verify the release workflow completed on all supported build runners and validate the published SHA-256 checksums before installation. Review changelog entries and security advisories before upgrading.

## 9. Incident response

If a token or private key may have been exposed, restrict network access immediately. Remove the affected value from `ABP_SERVER_TOKENS` (or replace `ABP_SERVER_TOKEN`) and restart the service; replace the certificate/key pair if the private key may be compromised; inspect host and firewall logs; remove unauthorized allowlist entries; and rebuild from a known reviewed commit. Preserve relevant evidence without copying secrets into public issues. Report implementation vulnerabilities through the private reporting path described in [SECURITY.md](../SECURITY.md).
