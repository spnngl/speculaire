//! A request path and a Range or traceparent header, from a runtime or a peer, must never panic, a range must lie in
//! the body, and a traceparent read writes back as it came.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| speculaire_fuzz::mirror_request(data));
