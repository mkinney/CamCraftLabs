//! Prints the plugin's manifest (`plugin.json`) for the package; package.sh runs it.
//! CamCraftLabs#1297. Provenance: our own code.

use std::process::ExitCode;

fn main() -> ExitCode {
    let manifest = shop_recipes_plugin::manifest::manifest(env!("CARGO_PKG_VERSION"));
    match serde_json::to_string_pretty(&manifest) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("shop-recipes-plugin-manifest: {e}");
            ExitCode::FAILURE
        }
    }
}
