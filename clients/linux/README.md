# Linux client

The Linux client in this alpha is the Rust command-line suite:

- `abp-client` sends one authenticated echo message.
- `abp-forward` exposes a loopback TCP port that forwards to one allowlisted address.
- `abp-socks` exposes a loopback SOCKS5 listener (CONNECT and UDP ASSOCIATE).

There is no TUN/TAP device, no NetworkManager plugin, and no system-wide VPN.
Build and run instructions are in the repository README and `docs/installation.md`.

Validate a client file before use:

```bash
abp-manager validate examples/client-socks.example.toml
```

The bearer token stays in `ABP_TOKEN`. Do not put it in the TOML file.
