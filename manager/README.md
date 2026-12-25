# ABP Manager

Version 0.1.0-alpha.2 ships a command-line manager, not a graphical control plane.

```bash
cargo run -p abp-node --bin abp-manager -- validate examples/server.example.toml
cargo run -p abp-node --bin abp-manager -- status --addr 127.0.0.1:9090
```

`validate` accepts a server or client TOML file. Files that contain a token,
password, or any unknown field are rejected.

`status` reads `GET /status` from the server's loopback diagnostics listener.
The JSON contains counters only: uptime, accepted connections, authentication
failures, active sessions, frame counts, and data-payload byte counts. It does
not return the bearer token, private key, certificate, allowlist, or payloads.

The status listener is optional (`status_listen` in the server file, or
`--status 127.0.0.1:9090`). Non-loopback status addresses are rejected.

A graphical manager, user database, and remote control API are not implemented.
