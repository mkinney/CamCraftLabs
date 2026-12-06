#![no_main]
//! Provenance: our own harness; the libFuzzer entry of the `post_stream` target.
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("post_stream", data));
