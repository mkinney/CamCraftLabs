#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `params_validate` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("params_validate", data));
