//! Prints the plugin's manifest (`plugin.json`) for the package; package.sh runs it.
//! CamCraftLabs#220. Original code.

use std::process::ExitCode;

fn main() -> ExitCode {
    let version = env!("CARGO_PKG_VERSION");
    match machinability_plugin::manifest::manifest(version)
        .and_then(|m| serde_json::to_string_pretty(&m).map_err(|e| e.to_string()))
    {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("machinability-plugin-manifest: {e}");
            ExitCode::FAILURE
        }
    }
}
