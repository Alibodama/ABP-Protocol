# Security Policy

## Status

ABP is experimental pre-release software. It has not undergone an independent security audit and must not be used for production traffic, sensitive communications, or as a replacement for a mature VPN or secure transport.

## Reporting a vulnerability

Please do not publish exploit details in a public issue. Use GitHub's private vulnerability reporting feature for this repository when it is enabled. If private reporting is unavailable, contact the project maintainer through a private channel listed on the GitHub profile and provide only the minimum details needed to establish a secure communication path.

Include the affected commit/version, impact, prerequisites, reproduction steps, and any proposed mitigation. Avoid attaching real credentials or third-party personal data.

## Security-critical contribution rules

- Do not invent cryptographic algorithms.
- Do not reuse an AEAD key/nonce pair across sessions or directions.
- Do not silently weaken validation or resource limits.
- Do not log traffic keys, authentication secrets, or plaintext payloads.
- Do not claim an audit, production readiness, forward secrecy, or secure key establishment unless implemented and supported by evidence.
- Protocol and cryptography changes require focused tests and maintainer review.

## Current operational restrictions

- The working data plane uses rustls TLS 1.3 for transport confidentiality, integrity, key establishment, and server certificate authentication.
- Clients must validate the server certificate chain and peer name. Never add a mode that disables verification.
- The server authorizes TCP destinations using an exact literal IP:port allowlist.
- SOCKS5 UDP ASSOCIATE is implemented by encapsulating each UDP datagram inside the authenticated TLS/TCP stream. The server resolves domain-name destinations and checks each resulting destination against the configured IP:port allowlist. This is not a raw UDP transport and inherits TCP head-of-line blocking.
- The local fixed-target forwarder and SOCKS5 listener have no independent local authentication and reject non-loopback bind addresses.
- The server uses a shared bearer token for all clients. There are no per-user identities, independent token rotation/revocation, per-IP rate limits, or a management API.
- Use high-entropy bearer tokens (for example, generate 32 random bytes with `openssl rand -hex 32`). Do not put real tokens in source control, command-line arguments, shell history, or logs.

See [SECURITY.md](SECURITY.md), the [Security Model](docs/security-model.md), and the [Operations Guide](docs/operations.md) for the complete current boundary and deployment guidance.
