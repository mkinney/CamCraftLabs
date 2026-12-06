//! cl-check CLI: runs the gouge and stock checks of the cases in a cases
//! file and writes the findings as JSON and text. Source: our own design.

use std::process::ExitCode;

use cl_check::case::CaseFile;
use cl_check::report;
use cl_check::run::{self, Options};

const USAGE: &str =
    "usage: cl-check run --cases <cases.toml> --camcraft <checkout> --host <ssh-host|local>
                    [--case <name>]... [--no-cl] [--no-sim] [--json <file>] [--limit <n>]

Runs, per case: the drop-cutter check of the posted NC program, the same
check of CamCraft's CL moves (--no-cl skips it), and the CAMotics cut-stock
check (--no-sim skips it). The containers must be up (pilot/clcheck/containers.sh).
Prints the text report; --json also writes the JSON report. Exit status 1
when there is a finding or an error.";

fn main() -> ExitCode {
    match real_main() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("cl-check: {e}");
            ExitCode::from(2)
        }
    }
}

fn real_main() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        return Err(USAGE.into());
    };
    if cmd != "run" {
        return Err(USAGE.into());
    }
    let (mut cases, mut camcraft, mut host, mut json) = (None, None, None, None);
    let (mut only, mut cl, mut sim, mut limit) = (Vec::new(), true, true, 20usize);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value\n{USAGE}"))
        };
        match a.as_str() {
            "--cases" => cases = Some(val()?),
            "--camcraft" => camcraft = Some(val()?),
            "--host" => host = Some(val()?),
            "--json" => json = Some(val()?),
            "--case" => only.push(val()?),
            "--limit" => limit = val()?.parse().map_err(|e| format!("--limit: {e}"))?,
            "--no-cl" => cl = false,
            "--no-sim" => sim = false,
            _ => return Err(format!("unknown argument {a}\n{USAGE}")),
        }
    }
    let (Some(cases), Some(camcraft), Some(host)) = (cases, camcraft, host) else {
        return Err(USAGE.into());
    };
    let text = std::fs::read_to_string(&cases).map_err(|e| format!("{cases}: {e}"))?;
    let file = CaseFile::parse(&text)?;
    let opt = Options {
        host: &host,
        camcraft: &camcraft,
        cl,
        sim,
    };
    let mut reports = Vec::new();
    for c in &file.case {
        if !only.is_empty() && !only.contains(&c.name) {
            continue;
        }
        eprintln!("cl-check: {}", c.name);
        reports.push(run::case(&file, c, &opt));
    }
    if reports.is_empty() {
        return Err("no case selected".into());
    }
    print!("{}", report::text(&reports, limit));
    if let Some(j) = json {
        let s = serde_json::to_string_pretty(&reports).map_err(|e| e.to_string())?;
        std::fs::write(&j, s + "\n").map_err(|e| format!("{j}: {e}"))?;
    }
    Ok(reports
        .iter()
        .all(|r| r.finding_count() == 0 && r.errors.is_empty()))
}
