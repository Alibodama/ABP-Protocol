# ABP/1 Protocol Specification — experimental draft

**Status:** experimental pre-release wire contract. ABP/1 is an application protocol carried inside a TLS 1.3 stream. This draft describes the implemented TCP framing, authentication, echo, and TCP relay messages only. It is not a complete VPN/tunneling specification or an interoperable Internet standard.

## 1. Secure transport

The implemented TCP profile requires TLS 1.3. The server presents an X.509 certificate and proves possession of its private key during the TLS handshake. A client must validate the certificate chain against its configured trust store and validate the peer name against the supplied server name. Certificate verification must never be bypassed.

The application layer uses a high-entropy bearer token to authorize the client after TLS establishment. This token is sent only inside the authenticated encrypted TLS channel. Tokens must be 32–512 bytes. The server computes SHA-256 over the configured token and compares the presented token digest in constant time. User identities, token rotation, and revocation are not yet implemented.

## 2. Integer encoding and limits

All multi-byte integers are unsigned and big-endian. The frame payload limit is 1,048,576 bytes (1 MiB). Receivers validate the fixed header and declared payload length before allocating the payload buffer. Implementations must additionally bound connections, timeouts, and other resources.

## 3. Frame header

Each ABP frame has a fixed 16-byte header:

| Offset | Size | Field | Rule |
|---:|---:|---|---|
| 0 | 4 | Magic | ASCII bytes ABP1 |
| 4 | 1 | Version | 1 |
| 5 | 1 | Message type | Defined below |
| 6 | 2 | Flags | Must be zero |
| 8 | 4 | Stream ID | Big-endian; must be zero in this alpha |
| 12 | 4 | Payload length | Big-endian; maximum 1 MiB |

The body is exactly payload_length bytes. Truncated frames, trailing bytes, invalid magic, unsupported version, unknown message types, nonzero flags, oversized lengths, and unsupported nonzero stream IDs are rejected.

## 4. Message types

| Value | Name | Implemented behavior |
|---:|---|---|
| 1 | ClientHello | Reserved; not used by the TLS profile |
| 2 | ServerHello | Reserved; not used by the TLS profile |
| 3 | ClientFinish | Reserved; not used by the TLS profile |
| 4 | Data | Echo payload in echo mode; relay payload bytes in an opened TCP forward |
| 5 | Close | Ends echo mode or half-closes the client-to-target direction |
| 6 | Ping | Server returns Pong with the same payload |
| 7 | Pong | Accepted and ignored by server |
| 8 | Error | Generic protocol/authentication/target error response |
| 9 | Auth | Client bearer-token authentication payload |
| 10 | AuthOk | Successful authentication acknowledgement; payload is ASCII ABP/1 |
| 11 | Open | UTF-8 literal IP:port requested for TCP forwarding |
| 12 | OpenOk | Server connected to the requested allowlisted target |

The token is never sent outside TLS. Open targets are literal SocketAddr values; DNS names are not sent to the server. For SOCKS5 domain-name requests, the local client resolves the name and sends the selected literal address. The server checks exact membership in ABP_ALLOWED_TARGETS before opening a remote TCP connection.

## 5. TCP state machine

1. TCP connection is established.
2. TLS 1.3 handshake completes and the client validates the server certificate and peer name.
3. Client sends one Auth frame on stream 0 with a 32–512 byte token payload.
4. Server validates the token and replies with AuthOk or Error. No application data is accepted before AuthOk.
5. Client may use echo mode by sending Data, or open forwarding mode by sending Open with a literal IP:port. A local SOCKS5 client maps each CONNECT request to one authenticated ABP session and one Open request.
6. In forwarding mode, the server connects only to a target exactly present in ABP_ALLOWED_TARGETS. It replies OpenOk or Error.
7. During forwarding, Data payload bytes are relayed in bounded 16 KiB chunks between the local TCP connection and the selected upstream TCP socket.
8. Close half-closes the client-to-target direction; the server may continue relaying the upstream response until the target closes. The server then sends Close to finish the ABP connection.

The server allows up to 128 concurrent connections, applies a 10-second TLS handshake and target-connect timeout, uses a 300-second frame/stream I/O timeout, and limits each payload to 1 MiB. The local forwarder also caps concurrent local sessions at 128.

## 6. SOCKS5 client profile

The optional local SOCKS5 listener supports the no-authentication method and the CONNECT command only. BIND and UDP ASSOCIATE are rejected. It accepts IPv4, IPv6, and domain-name address types. Domain names are resolved on the client machine; a selected literal IP:port is then sent in the ABP Open frame. The server allowlist remains authoritative. The local SOCKS5 and fixed-target forwarder listeners have no password authentication and reject non-loopback bind addresses; they are restricted to loopback.

## 7. Echo mode

For diagnostics, a client may send Data without first sending Open. The server returns the same Data payload. This mode proves end-to-end framing but does not forward to an external target.

## 8. Record-protection crate

The separate abp-crypto crate contains a sequence-numbered ChaCha20-Poly1305 record primitive. It is experimental and is not integrated into the TCP transport. Its keys and nonce prefixes are caller-supplied; no ABP key exchange or key schedule currently provisions them. It must not be treated as an additional independent protection layer or deployed directly.

## 9. Compatibility

Version 1 flags are reserved and must remain zero. Any incompatible change to header layout, message identifiers, authentication behavior, or stream semantics requires a protocol version change and conformance tests. New optional semantics must not change the interpretation of existing messages.
