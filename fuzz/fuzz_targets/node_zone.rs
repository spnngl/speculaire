//! The `Node` the API server answers, read for its zone label, must never panic when read.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| speculaire_fuzz::node_zone(data));
