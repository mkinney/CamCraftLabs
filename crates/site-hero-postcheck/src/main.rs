//! site-hero-postcheck: the real post checker output behind the picture at the top of the post
//! checker page (CamCraftLabs#1490). It runs the same code the browser page runs (the rlib of
//! postcheck-web) and prints the JSON page and picture read, so that scripts/site/heroes.py shows
//! the output of the tool itself, never a drawing of a result the tool did not give.
//! Provenance: our own design; the checks and their citations are the checker's own, with their
//! own sources.

use std::process::ExitCode;

use postcheck_web::report;

const USAGE: &str = "usage:
  site-hero-postcheck postcheck --control <id> --program <file.nc>
      the JSON the post checker page reads (report::check_json) for one control and program
  site-hero-postcheck --list-controls";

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

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("postcheck") => {
            let control = value(&args[1..], "--control")?;
            let program = std::fs::read_to_string(value(&args[1..], "--program")?)
                .map_err(|e| format!("the program file: {e}"))?;
            Ok(report::check_json(&control, "", &program))
        }
        Some("--list-controls") => Ok(report::controls_json()),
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
            eprintln!("site-hero-postcheck: {message}");
            ExitCode::FAILURE
        }
    }
}
