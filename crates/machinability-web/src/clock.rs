//! The clock for the limit on the search for another side (CamCraftLabs#1642). WebAssembly has none of its own,
//! so the page gives one: the only host function that the module really calls (web/glue.js).
//! Provenance: our own code.

/// Milliseconds since some fixed moment.
#[cfg(all(target_arch = "wasm32", feature = "page"))]
pub fn now_ms() -> f64 {
    #[link(wasm_import_module = "machinability")]
    unsafe extern "C" {
        safe fn now_ms() -> f64;
    }
    now_ms()
}

/// Milliseconds since the first call.
#[cfg(not(all(target_arch = "wasm32", feature = "page")))]
pub fn now_ms() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(std::time::Instant::now);
    start.elapsed().as_secs_f64() * 1000.0
}
