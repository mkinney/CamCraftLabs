#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `pocket_to_nc` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("pocket_to_nc", data));
