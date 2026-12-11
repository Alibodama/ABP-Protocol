# ABP Architecture (draft)

## Design goals

ABP is intended to become a modular secure networking protocol with a small, versioned wire contract and transport-independent session semantics. The initial implementation intentionally establishes only framing and record-protection primitives.

## Current code boundaries

```text
Application / future client or server (not implemented)
                 |
       Future session + handshake (not implemented)
                 |
       +---------+---------+
       |                   |
   abp-wire             abp-crypto
   framing              AEAD records
       |                   |
       +----- future transport adapter -----+
```

- `abp-wire` validates a fixed 16-byte header and bounded payload.
- `abp-crypto` protects ordered records when the caller already has directional traffic keys and nonce prefixes.
- No crate currently owns authentication, identity, the key schedule, socket I/O, connection lifecycle, or a tunnel device.

## Proposed future modules

The intended later boundaries are core types/configuration, authenticated handshake, key schedule, session state, record codec, TCP/UDP/QUIC transport adapters, server runtime, client SDK, and platform-specific applications. These are architectural targets, not implemented features.

## Transport decision

TCP is the first planned transport because it gives a simple ordered byte stream for validating the record layer. UDP and QUIC are deferred until congestion, retransmission, migration, datagram limits, and session recovery are specified and tested. The protocol must not equate transport connectivity with authenticated session state.

## Compatibility

Wire-format changes require a protocol-version decision and updates to `docs/protocol-spec.md`, parser tests, and compatibility notes. Unknown message types, nonzero reserved flags, unsupported versions, and oversized payloads are rejected in the current parser.
