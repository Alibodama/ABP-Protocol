use abp_wire::{Frame, MessageType, DEFAULT_MAX_PAYLOAD};
use std::time::Instant;

fn main() {
    let payload = vec![0xA5u8; 1024];
    let frame = Frame::new(MessageType::Data, 1, payload).expect("frame");
    let encoded = frame.encode().expect("encode");
    let iterations: u32 = 200_000;
    let mut sink = 0usize;

    let started = Instant::now();
    for _ in 0..iterations {
        let out = frame.encode().expect("encode");
        sink = sink.wrapping_add(out.len());
    }
    let encode_ns = started.elapsed().as_nanos() / u128::from(iterations);

    let started = Instant::now();
    for _ in 0..iterations {
        let decoded = Frame::decode(&encoded, DEFAULT_MAX_PAYLOAD).expect("decode");
        sink = sink.wrapping_add(decoded.payload.len());
    }
    let decode_ns = started.elapsed().as_nanos() / u128::from(iterations);

    println!("iterations={iterations}");
    println!("payload_bytes=1024");
    println!("encode_ns_per_op={encode_ns}");
    println!("decode_ns_per_op={decode_ns}");
    println!("sink={sink}");
}
