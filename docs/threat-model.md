# Threat Model

## Assets

- Confidentiality and integrity of data carried by the TLS 1.3 session.
- Authenticity of the server identity.
- Authorization of clients possessing any configured active bearer token.
- Availability and bounded memory/connection use.
- TLS certificate private key and application token.
- Server-side allowlist that constrains forwarding destinations.

## Network attacker

An active network attacker may observe, inject, modify, truncate, replay, reorder, or flood traffic. TLS 1.3 protects application bytes against passive observation and active modification when certificate validation succeeds. The protocol parser rejects malformed frames before allocating payload storage. Timeouts and connection caps reduce some resource-exhaustion risks.

## Authentication assumptions

The client must trust the configured CA certificate and use the correct server DNS name. A compromised or misissued trusted certificate can defeat server identity verification. Every active bearer token must be high entropy and confidential; anyone who obtains one can authenticate as a client. The server accepts a bounded set of 1–256 token digests, and an operator can revoke one by removing it from configuration and restarting the process. Tokens still share one destination policy; user identities, per-token authorization, and live revocation are not implemented.

## Forwarding controls

The client requests a literal IP:port using an Open frame. The server connects only when the exact SocketAddr exists in ABP_ALLOWED_TARGETS. DNS hostnames are resolved locally by the optional SOCKS5 client and are not sent to the server. A misconfigured allowlist can still expose sensitive internal services; operators must allowlist only necessary destinations and protect the ABP server.

The local SOCKS5 listener has no password authentication. An attacker who can access that listener may use any destination the server allowlist permits. Keep it bound to loopback unless another authentication/access-control layer is configured.

## Residual risks

1. The TCP forwarder and SOCKS5 client are not a system-wide VPN and do not implement IP routing or UDP.
2. Active tokens can be revoked only by changing the configured set and restarting; all active tokens share the same destination allowlist and have no individual identity.
3. There is no per-IP rate limit, per-user quota, or persistent operational audit log.
4. Endpoint compromise, stolen server private keys, compromised trust roots, and token theft are not mitigated.
5. The separate abp-crypto record primitive is not integrated into the TLS transport and has no key-establishment protocol.
6. No independent security review or external audit has been completed.

## Release gate

Do not call ABP a production VPN until a reviewed system-wide data plane, individual identity and credential lifecycle, cross-platform clients, abuse controls, fuzzing, integration tests, and an independent security assessment have been completed.
