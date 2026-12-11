# Security Policy

## Status

ABP is experimental pre-release software. It has not undergone an independent security audit and must not be used for production traffic, sensitive communications, or as a replacement for a mature VPN or secure transport.

## Reporting a vulnerability

Please do not publish exploit details in a public issue. Use GitHub's private vulnerability reporting feature for this repository when it is enabled. If private reporting is unavailable, contact the project maintainer through a private channel listed on the GitHub profile and provide only the minimum details needed to establish a secure communication path.

Include affected commit/version, impact, prerequisites, reproduction steps, and any proposed mitigation. Avoid attaching real credentials or third-party personal data.

## Security-critical contribution rules

- Do not invent cryptographic algorithms.
- Do not reuse an AEAD key/nonce pair across sessions or directions.
- Do not silently weaken validation or resource limits.
- Do not log traffic keys, authentication secrets, or plaintext payloads.
- Do not claim an audit, production readiness, forward secrecy, or secure key establishment unless implemented and supported by evidence.
- Protocol and cryptography changes require focused tests and maintainer review.

## Current operational restrictions

- The working TCP profile relies on rustls TLS 1.3 for transport confidentiality, integrity, key exchange, and server certificate authentication.
- The client must validate the server certificate chain and peer name. Never add a mode that disables verification.
- The server authorizes remote TCP destinations through an exact literal IP:port allowlist.
- The local fixed-target forwarder and SOCKS5 listener have no independent local authentication and reject non-loopback bind addresses.
- Use high-entropy bearer tokens (the examples use openssl rand -hex 32); do not put real tokens in source control, shell history, or logs.
- The alpha has no user-specific credentials, rotation/revocation, per-IP rate limits, or independent audit.
