//! Prints the plugin's manifest (`plugin.json`) for the package; package.sh runs it.
//! CamCraftLabs#742. Original code.

use std::process::ExitCode;

fn main() -> ExitCode {
    let version = env!("CARGO_PKG_VERSION");
    match make_parametric_plugin::manifest::manifest(version)
        .and_then(|m| serde_json::to_string_pretty(&m).map_err(|e| e.to_string()))
    {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("make-parametric-plugin-manifest: {e}");
            ExitCode::FAILURE
        }
    }
}
