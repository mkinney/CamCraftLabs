#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `contour_valid` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("contour_valid", data));
