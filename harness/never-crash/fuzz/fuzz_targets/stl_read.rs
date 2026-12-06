#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `stl_read` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("stl_read", data));
