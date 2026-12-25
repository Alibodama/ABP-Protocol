# Benchmarks

ABP does not publish estimated network throughput. The only measurement checked
into this repository is an in-process framing microbenchmark.

## Framing microbenchmark

Command:

```bash
cargo bench -p abp-wire --bench frame_codec
```

What it measures: encoding and decoding one 1024-byte `Data` frame, 200,000
iterations, release profile, single thread. It does not open a socket, perform
TLS, or move traffic across a network.

Result recorded on 2026-12-25 from one run on the development host
(`x86_64` Linux, Rust 1.99.0):

| Operation | Time per 1024-byte frame |
| --- | --- |
| Encode | 38 ns |
| Decode | 24 ns |

These numbers will change with CPU, compiler, and load. Re-run the command
before citing them. They are not a comparison with WireGuard, QUIC, or OpenVPN,
and they are not a claim about tunnel throughput, latency, or battery use.
