#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| never_crash::fuzz_check("params_validate", data));
