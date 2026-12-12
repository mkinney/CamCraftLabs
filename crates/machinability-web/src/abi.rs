//! The WebAssembly interface: plain exported functions and one shared buffer each way, like
//! nclint-web (no wasm-bindgen of our own). Original design.
//!
//! JavaScript calls `input_buffer(n)` to get the address of an `n`-byte area in the module's
//! memory and writes three UTF-8 texts there one after the other: the file name, the options
//! JSON and the STEP text (a null address means that `n` is over the limit: write nothing).
//! Then it calls `analyze(name_len, options_len, step_len)`, which
//! returns the length of the JSON answer at `output_ptr()`.

use std::cell::RefCell;

use crate::fixweb::fix_json;
use crate::report::analyze_json;
use crate::step::MAX_STEP_BYTES;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

const BAD_SIZE: &str = r#"{"ok":false,"error":"input is not the size that was announced"}"#;
const BAD_UTF8: &str = r#"{"ok":false,"error":"the file name or the options are not UTF-8 text"}"#;

fn set_output(text: String) -> usize {
    let len = text.len();
    OUTPUT.with(|o| *o.borrow_mut() = text);
    len
}

/// Largest input area: the largest STEP file (step.rs) and 1 MiB for the file name and the
/// options beside it.
pub const MAX_INPUT_BYTES: usize = MAX_STEP_BYTES + 1024 * 1024;

/// Makes the input area `len` bytes long and returns its address. More than `MAX_INPUT_BYTES` is
/// refused before any memory is taken: the area stays empty and the address is null (CamCraftLabs#379).
#[unsafe(no_mangle)]
pub extern "C" fn input_buffer(len: usize) -> *const u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.shrink_to_fit();
        if len > MAX_INPUT_BYTES {
            return std::ptr::null();
        }
        b.resize(len, 0);
        b.as_ptr()
    })
}

/// The address of the last answer.
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

/// Analyzes the STEP text in the input area. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn analyze(name_len: usize, options_len: usize, step_len: usize) -> usize {
    call(name_len, options_len, step_len, analyze_json)
}

/// Applies a fix to the STEP text in the input area; the second text is the fix request JSON
/// instead of the options (fixweb.rs). Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn fix(name_len: usize, request_len: usize, step_len: usize) -> usize {
    call(name_len, request_len, step_len, fix_json)
}

/// Puts the machine list of the picker (JSON) at `output_ptr()`; returns its length.
#[unsafe(no_mangle)]
pub extern "C" fn machines() -> usize {
    set_output(crate::report::machines_json())
}

fn call(
    name_len: usize,
    options_len: usize,
    step_len: usize,
    run: fn(&str, &str, &str) -> String,
) -> usize {
    let out = INPUT.with(|b| {
        let b = b.borrow();
        let ends = name_len
            .checked_add(options_len)
            .and_then(|o| o.checked_add(step_len).map(|s| (o, s)))
            .filter(|(_, s)| *s <= b.len());
        let Some((o_end, s_end)) = ends else {
            return BAD_SIZE.to_string();
        };
        // STEP text is ASCII by the standard; some writers put ISO-8859-1 bytes in names,
        // so a file that is not UTF-8 is read as ISO-8859-1 (each byte is one character).
        let raw = &b[o_end..s_end];
        let step: std::borrow::Cow<str> = match std::str::from_utf8(raw) {
            Ok(s) => s.into(),
            Err(_) => raw.iter().map(|&c| c as char).collect::<String>().into(),
        };
        match (
            std::str::from_utf8(&b[..name_len]),
            std::str::from_utf8(&b[name_len..o_end]),
        ) {
            (Ok(name), Ok(options)) => run(name, &step, options),
            _ => BAD_UTF8.to_string(),
        }
    });
    // The STEP text is no longer needed; give the memory back before the next file.
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.shrink_to_fit();
    });
    set_output(out)
}
