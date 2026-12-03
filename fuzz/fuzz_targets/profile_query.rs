//! Arbitrary bytes as the query of `/debug/pprof/profile` must never panic, nor read as a duration out of range.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| speculaire_fuzz::profile_query(data));
