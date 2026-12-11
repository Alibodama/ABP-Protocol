# ABP/0.1 Protocol Specification — working draft

**Status:** experimental draft; not an interoperability standard. This document describes only the framing and record-protection primitives present in the alpha source. The handshake and complete session protocol remain unspecified and unimplemented.

## 1. Integers and bounds

All multi-byte integers are unsigned and big-endian. The current maximum frame payload is 1,048,576 bytes (1 MiB). Implementations may configure a lower operational limit but must not exceed their local resource budget.

## 2. Frame header

Every frame begins with exactly 16 bytes:

| Offset | Size | Field | Rule |
|---:|---:|---|---|
| 0 | 4 | Magic | ASCII `ABP1` |
| 4 | 1 | Version | `1` for this draft |
| 5 | 1 | Message type | See table below |
| 6 | 2 | Flags | Must be zero in version 1 |
| 8 | 4 | Stream ID | Unsigned big-endian identifier; semantics are not yet implemented |
| 12 | 4 | Payload length | Unsigned big-endian byte count, at most 1 MiB |

Message types: `1` ClientHello, `2` ServerHello, `3` ClientFinish, `4` Data, `5` Close, `6` Ping, `7` Pong, `8` Error. The existence of these type identifiers does not imply that a handshake or server currently implements them.

A frame consists of the 16-byte header followed by exactly `payload_length` bytes. Truncated frames, trailing bytes, invalid magic, unsupported versions, unknown message types, nonzero flags, and lengths above the configured maximum are rejected.

## 3. Protected record primitive

The `abp-crypto` crate currently defines a separate ordered-record primitive:

```text
sequence_number (8 bytes, big-endian)
|| ChaCha20-Poly1305 ciphertext and 16-byte tag
```

Nonce construction is `nonce_prefix (4 bytes) || sequence_number (8 bytes)`. Associated data is the ASCII domain string `ABP/0.1 record`, followed by a one-byte direction identifier (`1` client-to-server, `2` server-to-client), followed by the eight-byte sequence number.

The opener accepts only the exact next sequence number. Authentication failure does not advance the sequence. Replay and out-of-order records are rejected. This is a stream-oriented primitive; datagram reordering/replay windows are not specified.

## 4. Key requirements and current gap

Keys are 32 bytes. Each session and direction requires a distinct traffic key and nonce prefix. Reusing a key/nonce pair is prohibited. The current source does not specify or implement authenticated key exchange, key derivation, identity binding, credential provisioning, rotation, or session resumption. Therefore the record primitive alone is not a deployable secure channel.

## 5. Handshake and lifecycle

ClientHello, ServerHello, and ClientFinish identifiers are reserved for future use. No normative handshake, transcript, authentication proof, negotiation policy, timeout behavior, or session state machine is specified yet. Implementations must not infer or improvise one from these identifiers.

## 6. Error handling and resource limits

Malformed frames must be rejected before payload-dependent allocation. Applications must additionally apply socket read/write deadlines, connection limits, per-peer quotas, and bounded queues. Error frames are not yet defined and should not be emitted by an implementation as if they had stable semantics.

## 7. Compatibility

Version 1 reserved flags must remain zero. Any incompatible change to field layout, parsing rules, record nonce/AAD rules, or message semantics requires a new protocol version and updated conformance tests.
