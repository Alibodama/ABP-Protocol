# Threat Model (initial)

## Assets

- Confidentiality and integrity of future application payloads.
- Authenticity of peers and session state (not yet implemented).
- Availability and bounded resource use of server/client processes.
- Long-term credentials and ephemeral/session secrets (credential handling not yet implemented).

## Adversaries

The design assumes an active network attacker may observe, inject, modify, truncate, replay, reorder, and flood packets; may connect repeatedly; and may send malformed lengths or unknown message types. A future deployment must also consider compromised endpoints, malicious configuration, dependency compromise, and denial of service.

## Current mitigations

The frame parser validates magic, version, message type, reserved flags, payload length, and exact total frame length. The record primitive authenticates ciphertext and binds direction and sequence; it rejects replay/reordering for one ordered stream.

## Major residual risks

1. There is no handshake or peer authentication. A caller could supply arbitrary or attacker-controlled keys.
2. There is no key schedule or enforced uniqueness of key/nonce-prefix pairs across sessions and directions. Reuse can catastrophically compromise AEAD security.
3. There is no server, socket timeout, connection limit, rate limit, queue bound, or operational telemetry.
4. No platform-specific secure storage or VPN/tunnel integration exists.
5. The code has not been compiled in the authoring environment and has not been independently audited.

## Out of scope for this alpha

Endpoint malware, physical access, compromised operating systems, traffic analysis, global passive observation, and legal/coercive threats are not mitigated by these primitives.

## Release gate

Do not call ABP production-ready until the handshake/key schedule, peer authorization, resource controls, real client/server interoperation, cross-platform behavior, fuzzing, dependency review, and independent security assessment have been completed and documented.
