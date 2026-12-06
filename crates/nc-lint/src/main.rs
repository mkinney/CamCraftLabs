//! nc-lint command line: `lint` applies a TOML rule set to NC files;
//! `readback` compares an NC file with an external interpreter's canonical output.

use std::process::ExitCode;

use nc_lint::readback::{IssueKind, NoiseList, compare};
use nc_lint::{RuleSet, Severity, canon, lint};

const USAGE: &str = "usage:
  nc-lint lint --rules <rules.toml> <file.nc>...
  nc-lint readback [--noise <noise.toml>] [--tol <units>] <file.nc> <file.canon>

lint exits 1 when a rule of severity error fires; readback exits 1 when an
issue is not explained by the noise list.";

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn run_lint(args: &[String]) -> Result<bool, String> {
    let mut rules = None;
    let mut files = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--rules" => rules = Some(it.next().ok_or("--rules needs a file")?),
            _ => files.push(a),
        }
    }
    let set = RuleSet::from_toml(&read(rules.ok_or("--rules is required")?)?)?;
    let mut failed = false;
    for f in files {
        for x in lint(&read(f)?, &set) {
            let sev = match x.severity {
                Severity::Error => {
                    failed = true;
                    "error"
                }
                Severity::Warning => "warning",
            };
            println!(
                "{f}:{}: {sev}[{}] {} (source: {})",
                x.line, x.rule, x.message, x.source
            );
        }
    }
    Ok(failed)
}

fn run_readback(args: &[String]) -> Result<bool, String> {
    let mut noise = NoiseList::default();
    let mut tol = 0.001;
    let mut files = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--noise" => {
                noise = NoiseList::from_toml(&read(it.next().ok_or("--noise needs a file")?)?)?
            }
            "--tol" => {
                let v = it.next().ok_or("--tol needs a number")?;
                tol = v.parse().map_err(|_| format!("bad --tol `{v}`"))?;
            }
            _ => files.push(a),
        }
    }
    let [nc, canon_file] = files.as_slice() else {
        return Err("readback needs <file.nc> <file.canon>".into());
    };
    let run = canon::parse(&read(canon_file)?);
    let rep = compare(&read(nc)?, &run, &noise, tol);
    let mut failed = false;
    for i in &rep.issues {
        let kind = match i.kind {
            IssueKind::InterpreterError => "interpreter-error",
            IssueKind::Missing => "missing-move",
            IssueKind::Mismatch => "mismatch",
        };
        let line = i.line.map_or("?".to_string(), |l| l.to_string());
        let tag = match &i.noise {
            Some(n) => format!("noise[{n}]"),
            None => {
                failed = true;
                "issue".to_string()
            }
        };
        println!("{nc}:{line}: {tag} {kind}: {}", i.message);
    }
    println!(
        "{nc}: summary: {} of {} commanded moves matched; interpreter printed {} moves",
        rep.matched, rep.expected, rep.canon_moves
    );
    Ok(failed)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("lint") => run_lint(&args[1..]),
        Some("readback") => run_readback(&args[1..]),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(e) => {
            eprintln!("nc-lint: {e}");
            ExitCode::from(2)
        }
    }
}
