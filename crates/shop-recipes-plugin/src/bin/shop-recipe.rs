//! Writes what a recipe makes without the plugin, to look at it and to check it:
//!   shop-recipe <recipe> '<form values as JSON>' <folder>
//! gives page.html, picture-<n>.svg, design.json (a script for `solidcraft-cli run|eval`) and
//! check.json (the volumes and the movement that the design must have).
//! CamCraftLabs#1297. Provenance: our own code.

use serde_json::{Value, json};
use shop_recipes_plugin::{check, page, things};
use std::path::Path;
use std::process::ExitCode;

fn write(folder: &Path, name: &str, text: &str) -> Result<(), String> {
    let path = folder.join(name);
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn make() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, values, folder] = args.as_slice() else {
        return Err("usage: shop-recipe <recipe> '<form values as JSON>' <folder>".into());
    };
    let thing = things::find(id).ok_or_else(|| format!("no recipe {id}"))?;
    let values: Value = serde_json::from_str(values).map_err(|e| format!("form values: {e}"))?;
    let plan = (thing.plan)(&values).map_err(|r| format!("{}: {}", r.field, r.reason))?;
    let folder = Path::new(folder);
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    write(folder, "page.html", &page::html(thing, &plan.recipe, &[]))?;
    for (k, p) in plan.recipe.pictures.iter().enumerate() {
        write(folder, &format!("picture-{}.svg", k + 1), &p.svg)?;
    }
    let commands: Vec<Value> = plan
        .script
        .iter()
        .map(|(command, params)| json!({"command": command, "params": params}))
        .collect();
    write(
        folder,
        "design.json",
        &json!({"commands": commands}).to_string(),
    )?;
    let motion = plan.motion.as_ref().map(|m| {
        let pairs: Vec<Value> = m
            .pairs
            .iter()
            .map(|p| json!({"gap": p.gap, "call": check::clearance_call(p)}))
            .collect();
        json!({"parameter": m.parameter, "unit": m.unit, "values": m.values, "pairs": pairs})
    });
    let volumes: Vec<Value> = plan
        .volumes
        .iter()
        .map(|(body, mm3)| json!({"body": body, "mm3": mm3}))
        .collect();
    let check = json!({"volumes": volumes, "motion": motion});
    write(folder, "check.json", &check.to_string())
}

fn main() -> ExitCode {
    match make() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("shop-recipe: {e}");
            ExitCode::FAILURE
        }
    }
}
