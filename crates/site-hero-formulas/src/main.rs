//! site-hero-formulas: the real formulas output behind the picture at the top of the formulas
//! page (CamCraftLabs#1490). It runs the same code the browser page runs (the rlib of
//! formulas-web) and prints the JSON page and picture read, so that scripts/site/heroes.py shows
//! the output of the tool itself, never a drawing of a result the tool did not give.
//! Provenance: our own design; the formulas and their sources are the formulas crate's own.

use std::process::ExitCode;

use formulas_web::calc;
use serde_json::{Value, json};

const USAGE: &str = "usage:
  site-hero-formulas formulas --id <calculator> --values <json-object>
      {\"info\": the calculator's record, \"compute\": the JSON the formulas page reads}
  site-hero-formulas --list-formulas";

/// The arguments after a flag that takes a value.
fn value(args: &[String], flag: &str) -> Result<String, String> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == flag {
            return it
                .next()
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value"));
        }
    }
    Err(format!("{flag} is missing"))
}

fn calculator(id: &str) -> Result<Value, String> {
    let list: Vec<Value> = serde_json::from_str(&calc::calculators_json())
        .map_err(|e| format!("calculators JSON: {e}"))?;
    list.into_iter()
        .find(|c| c.get("id").and_then(Value::as_str) == Some(id))
        .ok_or_else(|| format!("no calculator {id:?}"))
}

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("formulas") => {
            let id = value(&args[1..], "--id")?;
            let values = value(&args[1..], "--values")?;
            let info = calculator(&id)?;
            let compute: Value = serde_json::from_str(&calc::compute_json(&id, &values))
                .map_err(|e| format!("compute JSON: {e}"))?;
            Ok(json!({"info": info, "compute": compute}).to_string())
        }
        Some("--list-formulas") => Ok(calc::calculators_json()),
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("site-hero-formulas: {message}");
            ExitCode::FAILURE
        }
    }
}
