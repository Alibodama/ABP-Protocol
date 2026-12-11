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
