//! A SolidCraft design (`.sc`, `.solidcraft`) to STEP, in memory, for the web pages that check parts
//! (CamCraftLabs#255, CamCraftLabs#430; `web/` has the scripts they share). Provenance: SolidCraft's own engine (MIT OR Apache-2.0), linked as a
//! library and called the way `solidcraft-cli run <design> --out <part>.step` calls it: the
//! design is read with the model it keeps (`read_design_with_model`), opened in a session, and
//! exported with the `file.export` command. Nothing here reads the design format by hand.
//!
//! In the browser (wasm32) SolidCraft's file layer keeps files in memory: the STEP that
//! `file.export` writes is taken from there. Natively it is written to a temp file and read back.

mod abi;

use serde_json::json;
use solidcraft_engine::Session;
use std::sync::Once;

/// The path the design is opened under. SolidCraft resolves a linked design relative to it; on
/// the page there is no other file, so a design with links gets SolidCraft's own error.
const DESIGN_PATH: &str = "/design.sc";

/// The two first bytes of a zip file: a SolidCraft design is a zip container.
const ZIP: &[u8] = b"PK";

/// Reads a SolidCraft design from its bytes and gives the STEP that SolidCraft exports for it.
/// A design that SolidCraft cannot open, or one with a feature that failed, is an error: the
/// CLI refuses to export such a design too (no part is better than the wrong part).
pub fn design_to_step(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let max = max_design_bytes();
    if bytes.len() > max {
        return Err(format!(
            "the design is {} bytes; SolidCraft reads designs up to {max} bytes",
            bytes.len()
        ));
    }
    if !bytes.starts_with(ZIP) {
        return Err("this is not a SolidCraft design (a design file is a zip container)".into());
    }
    install();
    let (doc, saved) = solidcraft_engine::io::read_design_with_model(bytes)
        .map_err(|e| format!("SolidCraft cannot open the design: {e}"))?;
    let mut session =
        Session::opened_at_validating(doc, saved.as_ref(), Some(DESIGN_PATH), Default::default());
    failed_features(&session)?;
    let out = out_path();
    let reply = session
        .execute("file.export", &json!({ "path": out }))
        .map_err(|e| format!("SolidCraft cannot export the design to STEP: {e}"));
    let step = reply.and_then(|_| take(&out));
    remove(&out);
    step
}

/// The largest design SolidCraft reads (its own limit, the same as the CLI's).
pub fn max_design_bytes() -> usize {
    solidcraft_engine::io::limits::max_design_bytes()
}

/// SolidCraft's command families, installed once (the CLI does it in its `main`).
fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(solidcraft_engine_app::install);
}

/// The CLI writes no part when a feature of the timeline failed (it would be the part before
/// that feature): the page refuses it the same way, naming the features.
fn failed_features(session: &Session) -> Result<(), String> {
    let failed: Vec<String> = session
        .model
        .results
        .iter()
        .filter_map(|r| r.error.as_ref().map(|e| format!("{}: {e}", r.name)))
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "a feature of the design failed in SolidCraft, so there is no part to check ({})",
            failed.join("; ")
        ))
    }
}

#[cfg(target_arch = "wasm32")]
fn out_path() -> String {
    "/machinability-part.step".to_string()
}

#[cfg(target_arch = "wasm32")]
fn take(out: &str) -> Result<Vec<u8>, String> {
    solidcraft_engine::io::vfs::take_writes()
        .into_iter()
        .find(|(p, _)| p == out)
        .map(|(_, b)| b)
        .ok_or_else(|| "SolidCraft wrote no STEP file".to_string())
}

#[cfg(target_arch = "wasm32")]
fn remove(_out: &str) {}

/// A fresh temp file name: process id, time and a counter, so two designs at once do not clash.
#[cfg(not(target_arch = "wasm32"))]
fn out_path() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir()
        .join(format!(
            "machinability-sc-{}-{nanos}-{n}.step",
            std::process::id()
        ))
        .display()
        .to_string()
}

#[cfg(not(target_arch = "wasm32"))]
fn take(out: &str) -> Result<Vec<u8>, String> {
    std::fs::read(out).map_err(|e| format!("SolidCraft wrote no STEP file: {e}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn remove(out: &str) {
    let _ = std::fs::remove_file(out);
}
