//! The WebAssembly interface of the design reader (CamCraftLabs#255): one function, exported
//! through wasm-bindgen. SolidCraft's engine reads the clock and random numbers through
//! wasm-bindgen host imports (web-time, getrandom), so this module, unlike machinability-web's,
//! needs wasm-bindgen's generated JavaScript (web/engine.js loads it). Built natively too, only so
//! that clippy checks it there. Original design.

use wasm_bindgen::prelude::wasm_bindgen;

/// The design's bytes in, the STEP file's bytes out; an error is a JavaScript exception with
/// the message (a string).
#[wasm_bindgen]
pub fn design_to_step(design: &[u8]) -> Result<Vec<u8>, String> {
    crate::design_to_step(design)
}
