#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `region_ops` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("region_ops", data));
