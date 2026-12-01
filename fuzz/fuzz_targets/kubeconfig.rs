//! The kubeconfig kubeadm writes for kubelet, read for its API server, must never panic when read.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| speculaire_fuzz::kubeconfig(data));
