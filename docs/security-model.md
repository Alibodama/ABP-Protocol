# Security Model (alpha)

## Implemented protections

- Strict fixed-header parsing and configurable maximum payload validation in `abp-wire`.
- ChaCha20-Poly1305 authenticated encryption for records in `abp-crypto`.
- Direction binding and sequence binding through associated data.
- Strict monotonically increasing sequence checks, which reject replay and reordering for the current ordered-stream use case.
- Stored traffic-key byte arrays are wrapped in `Zeroizing` and cleared when the wrapper is dropped.

## Not implemented

- Peer identity or credential management.
- Authenticated ephemeral key exchange.
- Transcript authentication or key confirmation.
- A key derivation function/key schedule.
- Automatic key rotation, session resumption, or secure deletion guarantees for all copies.
- Socket integration, transport security policy, tunnel routing, DNS handling, or platform VPN integration.
- Independent cryptographic review or security audit.

## Integration requirements

The record API is unsafe to deploy unless the caller obtains keys from a reviewed authenticated key-establishment protocol and guarantees unique keys and nonce prefixes per session and direction. Never use the same key/prefix for both directions. Never restart a sequence counter while retaining its key/prefix. Never use a predictable nonce prefix to compensate for key reuse.

A future key schedule should use an established KDF (for example HKDF-SHA-256) over a transcript-bound authenticated ephemeral shared secret, derive separate client-to-server and server-to-client keys and nonce prefixes with explicit labels, and define key-confirmation and rekey transitions. Those statements are design requirements, not a claim that this mechanism already exists in code.
