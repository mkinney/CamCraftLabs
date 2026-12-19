//! The WebAssembly interface: plain exported functions and one shared buffer each way, so
//! there is no wasm-bindgen. Original design, the same form as `nclint-web`'s interface.
//!
//! JavaScript calls `input_buffer(n)` to get the address of an `n`-byte area in the module's
//! memory (null when `n` is over the limit), writes the UTF-8 text there, then calls
//! `check(control_len, limits_len, program_len)` (the control id, the machine limits as JSON or
//! nothing, and the program, one right after the other) or `controls()`. Each returns the length
//! of the JSON result, which is read at `output_ptr()`.

use std::cell::RefCell;

use crate::report::{check_json, controls_json};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

const BAD_SIZE: &str = r#"{"ok":false,"error":"input is not the size that was announced"}"#;
const BAD_UTF8: &str = r#"{"ok":false,"error":"the program is not UTF-8 text"}"#;

/// Largest program that the page reads (bytes), the same as web/files.js `MAX_FILE_MB`.
pub const MAX_PROGRAM_BYTES: usize = 64 * 1024 * 1024;
/// Largest input area: the largest program and 4 KiB for the control id and the limits beside it.
pub const MAX_INPUT_BYTES: usize = MAX_PROGRAM_BYTES + 4096;

fn set_output(text: String) -> usize {
    let len = text.len();
    OUTPUT.with(|o| *o.borrow_mut() = text);
    len
}

/// Makes the input area `len` bytes long and returns its address. More than `MAX_INPUT_BYTES` is
/// refused before any memory is taken: the area stays empty and the address is null.
#[unsafe(no_mangle)]
pub extern "C" fn input_buffer(len: usize) -> *const u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        if len > MAX_INPUT_BYTES {
            return std::ptr::null();
        }
        b.resize(len, 0);
        b.as_ptr()
    })
}

/// The address of the last result.
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

/// The controls with a built-in binding, as JSON. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn controls() -> usize {
    set_output(controls_json())
}

/// Checks the program in the input area, which holds the control id, the machine limits (JSON; no
/// bytes for none) and the program. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn check(control_len: usize, limits_len: usize, program_len: usize) -> usize {
    let out = INPUT.with(|b| {
        let b = b.borrow();
        let parts = control_len
            .checked_add(limits_len)
            .and_then(|program| Some((program, program.checked_add(program_len)?)));
        let Some((program, end)) = parts.filter(|(_, end)| *end <= b.len()) else {
            return BAD_SIZE.to_string();
        };
        match (
            std::str::from_utf8(&b[..control_len]),
            std::str::from_utf8(&b[control_len..program]),
            std::str::from_utf8(&b[program..end]),
        ) {
            (Ok(control), Ok(limits), Ok(text)) => check_json(control, limits, text),
            _ => BAD_UTF8.to_string(),
        }
    });
    set_output(out)
}
