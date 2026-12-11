# Threat Model

## Assets

- Confidentiality and integrity of data carried by the TLS 1.3 session.
- Authenticity of the server identity.
- Authorization of clients possessing the bearer token.
- Availability and bounded memory/connection use.
- TLS certificate private key and application token.
- Server-side allowlist that constrains forwarding destinations.

## Network attacker

An active network attacker may observe, inject, modify, truncate, replay, reorder, or flood traffic. TLS 1.3 protects application bytes against passive observation and active modification when certificate validation succeeds. The protocol parser rejects malformed frames before allocating payload storage. Timeouts and connection caps reduce some resource-exhaustion risks.

## Authentication assumptions

The client must trust the configured CA certificate and use the correct server DNS name. A compromised or misissued trusted certificate can defeat server identity verification. The bearer token must be high entropy and confidential; anyone who obtains it can authenticate as a client. The current server has no user-specific credentials, rotation, or revocation.

## Forwarding controls

The client requests a literal IP:port using an Open frame. The server connects only when the exact SocketAddr exists in ABP_ALLOWED_TARGETS. DNS hostnames are not accepted, reducing DNS rebinding and arbitrary-host open-proxy exposure. A misconfigured allowlist can still expose sensitive internal services; operators must allowlist only necessary destinations and protect the ABP server.

## Residual risks

1. The TCP forwarder is not a system-wide VPN and does not implement IP routing, DNS proxying, or UDP.
2. The application token is shared among all clients and cannot be individually revoked.
3. There is no per-IP rate limit, per-user quota, or persistent operational audit log.
4. Endpoint compromise, stolen server private keys, compromised trust roots, and token theft are not mitigated.
5. The separate abp-crypto record primitive is not integrated into the TLS transport and has no key-establishment protocol.
6. No independent security review or external audit has been completed.

## Release gate

Do not call ABP a production VPN until a reviewed system-wide data plane, individual identity and credential lifecycle, cross-platform clients, abuse controls, fuzzing, integration tests, and an independent security assessment have been completed.
