#![no_main]

use abp_node::socks5_udp::{encode_datagram, parse_datagram};
use libfuzzer_sys::fuzz_target;
use std::net::SocketAddr;

fuzz_target!(|data: &[u8]| {
    let _ = parse_datagram(data);

    // Exercise response encoding with arbitrary payload lengths and a
    // deterministic source endpoint. Oversized packets must be rejected.
    let source: SocketAddr = "192.0.2.1:53".parse().expect("valid fixed socket address");
    let _ = encode_datagram(source, data);
});
