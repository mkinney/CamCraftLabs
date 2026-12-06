#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `kernel_region` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("kernel_region", data));
