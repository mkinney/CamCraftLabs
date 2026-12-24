//! The WebAssembly interface of the moldability page: three exported functions on the buffers of
//! machinability-web (its abi.rs gives `input_buffer` and `output_ptr` to this module too).
//! Original design; no wasm-bindgen.

use crate::report::{check_json, choices_in_json, choices_json};
use machinability_web::abi::{call, set_output};

/// Checks the part file in the input area (the file name, the options JSON, then the file's
/// bytes). Returns the length of the JSON answer.
#[unsafe(no_mangle)]
pub extern "C" fn check(name_len: usize, options_len: usize, file_len: usize) -> usize {
    call(name_len, options_len, file_len, check_json)
}

/// Puts the processes and their materials (JSON) at `output_ptr()`; returns its length.
#[unsafe(no_mangle)]
pub extern "C" fn choices() -> usize {
    set_output(choices_json())
}

/// [`choices`] in the language of the options JSON (CamCraftLabs#1107); the name and the file are
/// empty. Returns the length of the JSON answer.
#[unsafe(no_mangle)]
pub extern "C" fn choices_in(name_len: usize, options_len: usize, file_len: usize) -> usize {
    call(name_len, options_len, file_len, |_, _, options| {
        choices_in_json(options)
    })
}
