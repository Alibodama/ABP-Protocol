# Threat Model

## Assets

- Confidentiality and integrity of bytes carried by the TLS 1.3 session.
- Authenticity of the ABP server identity.
- Authorization of clients possessing any configured active bearer token.
- Availability and bounded memory/connection use.
- TLS certificate private key and application token.
- Server-side destination allowlist that constrains TCP and UDP forwarding.

## Network attacker

An active network attacker may observe, inject, modify, truncate, replay, reorder, or flood traffic. TLS 1.3 protects application bytes against passive observation and active modification when certificate validation succeeds. The protocol parser rejects malformed frames before allocating payload storage. Timeouts and connection caps reduce some resource-exhaustion risks.

The server certificate and name validation are mandatory. A compromised or misissued trusted certificate can defeat server identity verification. Disabling certificate verification is not an acceptable workaround.

## Authentication assumptions

The client must trust the configured CA certificate and use the correct server DNS name. Each bearer token must be high entropy and confidential; anyone who obtains an active token can authenticate as a client. The server accepts a bounded set of active tokens and operators can revoke one by removing it from configuration and restarting the process. Tokens still share one destination policy, so the system cannot distinguish users or assign per-token permissions. There is no live revocation API, mutual TLS client authentication, per-user quota, or per-source-IP rate limit.

## TCP forwarding controls

For ABP Open TCP forwarding, the client requests a literal IP:port. The server connects only when that exact SocketAddr exists in `ABP_ALLOWED_TARGETS`.

For SOCKS5 CONNECT, domain names are resolved by the client; the selected literal IP:port is sent to the server and checked against the same exact allowlist. DNS resolution on the client does not grant permission to an address that is absent from the server allowlist.

A misconfigured allowlist can still expose sensitive internal services. Treat it as egress policy, keep it minimal, and enforce an independent host firewall. The server allowlist is not a substitute for network segmentation.

## SOCKS5 UDP ASSOCIATE

The SOCKS5 client binds its UDP relay to the same local IP as its TCP control connection. It accepts UDP packets only from that peer IP and pins the first accepted UDP source endpoint for the lifetime of the association.

Complete SOCKS5 UDP datagrams are carried inside ABP Data frames over the authenticated TLS/TCP session. They are not raw UDP packets on the ABP network path and inherit TCP head-of-line blocking.

The server resolves domain-name UDP destinations and selects a resolved literal IP:port only if it exactly matches an entry in `ABP_ALLOWED_TARGETS`. Each datagram is checked independently. Responses are forwarded only when the observed upstream source IP:port is present in the same allowlist. SOCKS5 fragmentation is rejected.

This policy limits destinations but does not provide a full per-user or per-application authorization model: all authenticated clients share the same token and destination set.

## Local proxy boundary

The local fixed-target forwarder and SOCKS5 listener do not require a separate local password. Their binaries reject non-loopback listener addresses, preventing accidental exposure as a LAN or public open proxy. Processes able to connect to the host's loopback interface may still use the local proxy; host access control remains important.

## Residual risks

1. The CLI forwarder and SOCKS5 proxy are not a system-wide VPN. They do not create a TUN/TAP interface or route all device traffic.
2. SOCKS5 UDP datagrams are transported over TLS/TCP; there is no raw UDP tunnel or QUIC transport.
3. Active application tokens can be individually removed from the configured set with a restart, but they cannot be assigned per-user permissions or destination policies.
4. There is no per-source-IP rate limiting, per-user quota, persistent audit log, or management API.
5. Endpoint compromise, stolen server private keys, compromised trust roots, and token theft are not mitigated.
6. The separate `abp-crypto` record primitive is not integrated into the TLS transport and has no key-establishment protocol.
7. No independent security review or external audit has been completed.

## Release gate

Do not call ABP a production VPN until a reviewed system-wide data plane, individual identity and credential lifecycle, cross-platform clients, abuse controls, parser fuzzing, integration tests, and an independent security assessment have been completed.
