//! Command-line use of camcraft-postcheck (CamCraftLabs#663): check posted programs for one
//! control and print the findings with their citations. Our own code.
//!
//! cargo run -p camcraft-postcheck --example postcheck -- --control tormach-pathpilot \
//!     [--limits limits.json] [--json] [--max N] program.nc ...
//!
//! Exit code: 0 no errors, 1 at least one program has an error, 2 usage or input error.

use std::collections::BTreeMap;
use std::process::ExitCode;

use camcraft_postcheck::{Binding, Limits, Report, check};

struct Args {
    control: String,
    limits: Option<String>,
    json: bool,
    max: usize,
    files: Vec<String>,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        control: String::new(),
        limits: None,
        json: false,
        max: 5,
        files: Vec::new(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        match x.as_str() {
            "--control" => a.control = it.next().ok_or("--control needs a value")?,
            "--limits" => a.limits = Some(it.next().ok_or("--limits needs a file")?),
            "--json" => a.json = true,
            "--max" => {
                a.max = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or("--max needs a number")?;
            }
            f => a.files.push(f.to_string()),
        }
    }
    if a.control.is_empty() || a.files.is_empty() {
        return Err("usage: postcheck --control <control> [--limits f.json] [--json] [--max N] <program>...".into());
    }
    Ok(a)
}

fn print(path: &str, r: &Report, max: usize) {
    let errors = r
        .findings
        .iter()
        .filter(|f| f.severity == camcraft_postcheck::Severity::Error)
        .count();
    println!(
        "== {path}: {} blocks, {} findings ({errors} errors), {} lines not checked",
        r.blocks,
        r.findings.len(),
        r.skipped_total
    );
    let c = r.checked;
    println!(
        "  checked: {} feed moves, {} arcs ({} radius pairs compared), {} cycle blocks, {} tool changes",
        c.feed_moves, c.arcs, c.arc_radii_compared, c.cycle_blocks, c.tool_changes
    );
    let mut by_check: BTreeMap<&str, Vec<&camcraft_postcheck::Finding>> = BTreeMap::new();
    for f in &r.findings {
        by_check.entry(f.check).or_default().push(f);
    }
    for (check, fs) in by_check {
        println!("  {check}: {} ({:?})", fs.len(), fs[0].severity);
        for f in fs.iter().take(max) {
            println!("    line {}: {}", f.line, f.message);
        }
        // Rules with one check name can rest on different facts.
        let mut cites: Vec<String> = Vec::new();
        for f in &fs {
            let cite = f.cite.to_string();
            if !cites.contains(&cite) {
                println!("    cites {cite}");
                cites.push(cite);
            }
        }
    }
    let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &r.skipped {
        *reasons.entry(s.reason.as_str()).or_default() += 1;
    }
    for (why, n) in reasons {
        println!(
            "  not checked: {why} ({n} of the first {} kept)",
            r.skipped.len()
        );
    }
    let not: Vec<&str> = r.not_covered().map(|c| c.name()).collect();
    if !not.is_empty() {
        println!("  not covered for {}: {}", r.control, not.join(", "));
    }
}

fn main() -> ExitCode {
    let args = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let binding = match Binding::builtin(&args.control) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let limits = match args.limits.as_deref().map(std::fs::read_to_string) {
        None => None,
        Some(Ok(t)) => match Limits::from_json(&t) {
            Ok(l) => Some(l),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
        Some(Err(e)) => {
            eprintln!("limits: {e}");
            return ExitCode::from(2);
        }
    };
    let mut failed = false;
    for path in &args.files {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{path}: {e}");
                return ExitCode::from(2);
            }
        };
        let report = match check(&text, &binding, limits.as_ref()) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        failed |= report.fails();
        if args.json {
            match serde_json::to_string(&report) {
                Ok(j) => println!("{j}"),
                Err(e) => eprintln!("{path}: {e}"),
            }
        } else {
            print(path, &report, args.max);
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
