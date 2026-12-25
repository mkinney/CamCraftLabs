//! Reads a STEP file from stdin with the page's own reader and writes the B-rep facts as JSON, the
//! form of tools/step-reader, for a computer that has neither Docker nor OpenCascade:
//! `MACHINABILITY_READER="target/debug/examples/step_to_brep"` (CamCraftLabs#1296). The arguments
//! that the command line passes to a reader are ignored.
//! Provenance: our own code.

use std::io::{Read, Write};
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let mut text = String::new();
    let mut input = std::io::stdin().lock();
    input
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    let brep = machinability_web::step::read(&text)?;
    let json = serde_json::to_string(&brep).map_err(|e| e.to_string())?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{json}").map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
