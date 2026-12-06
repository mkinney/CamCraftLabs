#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `step_read` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("step_read", data));
