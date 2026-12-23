//! The WebAssembly interface: plain exported functions and one shared buffer each way, so
//! there is no wasm-bindgen. Original design.
//!
//! JavaScript calls `input_buffer(n)` to get the address of an `n`-byte area in the module's
//! memory (null when `n` is over the limit), writes the UTF-8 text there, then calls `lint(control_len, program_len)` (the
//! control id first, the program right after it), `taper(request_len, program_len)` (a JSON
//! request first), `controls()` or `machines()`. Each returns the length of
//! the JSON result, which is read at `output_ptr()`.

use std::cell::RefCell;

use crate::report::{controls_json, lint_json};
use crate::taper::{machines_json, taper_json};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

const BAD_SIZE: &str = r#"{"ok":false,"error":"input is not the size that was announced"}"#;
const BAD_UTF8: &str = r#"{"ok":false,"error":"the program is not UTF-8 text"}"#;

fn set_output(text: String) -> usize {
    let len = text.len();
    OUTPUT.with(|o| *o.borrow_mut() = text);
    len
}

/// Largest program that the page reads (bytes), the same as web/files.js `MAX_FILE_MB`.
pub const MAX_PROGRAM_BYTES: usize = 64 * 1024 * 1024;
/// Largest input area: the largest program and 1 KiB for the text beside it.
pub const MAX_INPUT_BYTES: usize = MAX_PROGRAM_BYTES + 1024;

/// Makes the input area `len` bytes long and returns its address. More than `MAX_INPUT_BYTES` is
/// refused before any memory is taken: the area stays empty and the address is null (CamCraftLabs#379).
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

/// The controls with rule sets, as JSON. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn controls() -> usize {
    set_output(controls_json())
}

/// The wire EDM machines, as JSON. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn machines() -> usize {
    set_output(machines_json())
}

/// Lints the program in the input area. The area holds the control id (`control_len` bytes)
/// followed by the program (`program_len` bytes). Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn lint(control_len: usize, program_len: usize) -> usize {
    on_input(control_len, program_len, lint_json)
}

/// Checks the taper of the program in the input area, which holds the request (`request_len`
/// bytes, see [`taper_json`]) followed by the program. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn taper(request_len: usize, program_len: usize) -> usize {
    on_input(request_len, program_len, taper_json)
}

/// Gives `answer` the two texts of the input area, the first `first_len` bytes long.
fn on_input(first_len: usize, program_len: usize, answer: fn(&str, &str) -> String) -> usize {
    let out = INPUT.with(|b| {
        let b = b.borrow();
        let Some(end) = first_len.checked_add(program_len).filter(|e| *e <= b.len()) else {
            return BAD_SIZE.to_string();
        };
        match (
            std::str::from_utf8(&b[..first_len]),
            std::str::from_utf8(&b[first_len..end]),
        ) {
            (Ok(first), Ok(program)) => answer(first, program),
            _ => BAD_UTF8.to_string(),
        }
    });
    set_output(out)
}
