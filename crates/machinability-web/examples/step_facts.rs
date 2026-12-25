//! Reads a STEP file on stdin with the reader of the web page and the plugin, and writes the B-rep
//! facts as JSON, the form that `machinability analyze` takes: a way to make a test part's
//! `.brep.json` on a computer without the reader container (CamCraftLabs#1295).
//! Provenance: our own code on our own reader.

use std::io::Read;

fn main() -> Result<(), String> {
    let mut text = String::new();
    let read = std::io::stdin().read_to_string(&mut text);
    read.map_err(|e| e.to_string())?;
    let brep = machinability_web::step::read(&text)?;
    let json = serde_json::to_string(&brep).map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}
