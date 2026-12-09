//! The WebAssembly interface: plain exported functions and one shared buffer each way, so
//! there is no wasm-bindgen. Original design, the same form as `nclint-web`'s interface.
//!
//! JavaScript calls `input_buffer(n)` to get the address of an `n`-byte area in the module's
//! memory, writes UTF-8 text there, then calls `compute(id_len, values_len)` (the calculator id
//! first, then a JSON object of input values) or `calculators()`. Each returns the length of the
//! JSON result, which is read at `output_ptr()`.

use std::cell::RefCell;

use crate::calc::{calculators_json, compute_json};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

const BAD_SIZE: &str = r#"{"ok":false,"error":"input is not the size that was announced"}"#;
const BAD_UTF8: &str = r#"{"ok":false,"error":"the input is not UTF-8 text"}"#;

fn set_output(text: String) -> usize {
    let len = text.len();
    OUTPUT.with(|o| *o.borrow_mut() = text);
    len
}

/// Makes the input area `len` bytes long and returns its address.
#[unsafe(no_mangle)]
pub extern "C" fn input_buffer(len: usize) -> *const u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_ptr()
    })
}

/// The address of the last result.
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

/// The calculators with their inputs, outputs and sources, as JSON. Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn calculators() -> usize {
    set_output(calculators_json())
}

/// Runs one calculator. The input area holds the calculator id (`id_len` bytes) followed by a
/// JSON object of input values (`values_len` bytes). Returns the JSON length.
#[unsafe(no_mangle)]
pub extern "C" fn compute(id_len: usize, values_len: usize) -> usize {
    let out = INPUT.with(|b| {
        let b = b.borrow();
        let Some(end) = id_len.checked_add(values_len).filter(|e| *e <= b.len()) else {
            return BAD_SIZE.to_string();
        };
        match (
            std::str::from_utf8(&b[..id_len]),
            std::str::from_utf8(&b[id_len..end]),
        ) {
            (Ok(id), Ok(values)) => compute_json(id, values),
            _ => BAD_UTF8.to_string(),
        }
    });
    set_output(out)
}
