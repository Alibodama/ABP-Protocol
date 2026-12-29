#![no_main]

use abp_wire::{Frame, Header, DEFAULT_MAX_PAYLOAD};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = Header::decode(data, DEFAULT_MAX_PAYLOAD);
    let _ = Frame::decode(data, DEFAULT_MAX_PAYLOAD);
});
