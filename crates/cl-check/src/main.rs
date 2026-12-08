//! cl-check CLI: runs the gouge and stock checks of the cases in a cases
//! file and writes the findings as JSON and text. Source: our own design.

use std::process::ExitCode;

use cl_check::case::CaseFile;
use cl_check::report;
use cl_check::run::{self, Options};

const USAGE: &str =
    "usage: cl-check run --cases <cases.toml> --camcraft <checkout> --host <ssh-host|local>
                    [--case <name>]... [--no-cl] [--no-sim] [--json <file>] [--limit <n>]
                    [--format brief|text|markdown|json]
       cl-check multiaxis --case <case.toml> [--limit <n>] [--format brief|text|markdown|json]
       cl-check lathe --case <case.toml>... [--camcraft <checkout>] [--limit <n>]
                    [--format brief|text|markdown|json]

lathe checks a 2-axis turning program in pure Rust (no containers): the insert
shape against the turned profile of the part (gouge, rapid gouge, leftover).
A case path that begins with camcraft: is read from the --camcraft checkout.

multiaxis checks a simultaneous 4/5-axis program in pure Rust (no containers):
gouge of the flutes against the part mesh, and the holder and fixtures against
the part, the stock and the tool. The case file names the machine (.mch), the
program, the part mesh, the tool and the fixtures (pilot/clcheck/multiaxis/).

Runs, per case: the drop-cutter check of the posted NC program, the same
check of CamCraft's CL moves (--no-cl skips that oracle run; an indexed case
still reads the CL axes for the posted-axis comparison), and the CAMotics
cut-stock check (--no-sim skips it). The containers must be up
(pilot/clcheck/containers.sh).
Prints the brief report (the default), or with --format each finding in the
shared form (what, why, severity, suggestions, rule id) as text, Markdown or
JSON; --json also writes the JSON report. Exit status 1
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

/// `cl-check multiaxis`: one case file, no containers.
fn multiaxis(args: &[String]) -> Result<bool, String> {
    use cl_check::multiaxis::{case, check::Tolerances, report as ma};
    let (mut path, mut limit, mut format) = (None, 20usize, String::from("brief"));
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value\n{USAGE}"))
        };
        match a.as_str() {
            "--case" => path = Some(val()?),
            "--limit" => limit = val()?.parse().map_err(|e| format!("--limit: {e}"))?,
            "--format" => {
                format = val()?;
                if !["brief", "text", "markdown", "json"].contains(&format.as_str()) {
                    return Err(format!("--format: brief, text, markdown or json\n{USAGE}"));
                }
            }
            _ => return Err(format!("unknown argument {a}\n{USAGE}")),
        }
    }
    let path = path.ok_or_else(|| USAGE.to_string())?;
    let (c, out) = case::run_file(std::path::Path::new(&path))?;
    if format == "brief" {
        print!("{}", ma::text(&c.name, &out, limit));
    } else {
        let tol = Tolerances {
            gouge: c.tolerance.gouge,
            clearance: c.tolerance.clearance,
        };
        let all: Vec<_> = out
            .findings
            .iter()
            .map(|f| ma::shared(f, &c.name, &c.nc, &tol))
            .collect();
        match format.as_str() {
            "text" => all
                .iter()
                .for_each(|f| println!("{}", findings::render_text(f))),
            "markdown" => println!("{}", findings::render_markdown(&all)),
            _ => println!("{}", findings::Report::new(all).to_json()?),
        }
    }
    Ok(out.findings.is_empty())
}

/// `cl-check lathe`: one or more lathe case files, no containers.
fn lathe(args: &[String]) -> Result<bool, String> {
    use cl_check::lathe::{case, report as lr};
    let (mut paths, mut camcraft, mut limit) = (Vec::new(), None, 20usize);
    let mut format = String::from("brief");
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value\n{USAGE}"))
        };
        match a.as_str() {
            "--case" => paths.push(val()?),
            "--camcraft" => camcraft = Some(std::path::PathBuf::from(val()?)),
            "--limit" => limit = val()?.parse().map_err(|e| format!("--limit: {e}"))?,
            "--format" => {
                format = val()?;
                if !["brief", "text", "markdown", "json"].contains(&format.as_str()) {
                    return Err(format!("--format: brief, text, markdown or json\n{USAGE}"));
                }
            }
            _ => return Err(format!("unknown argument {a}\n{USAGE}")),
        }
    }
    if paths.is_empty() {
        return Err(USAGE.into());
    }
    let (mut all, mut clean) = (Vec::new(), true);
    for p in &paths {
        let (c, out) = case::run_file(std::path::Path::new(p), camcraft.as_deref())?;
        clean &= out.findings.is_empty();
        if format == "brief" {
            print!("{}", lr::text(&c.name, &out, limit, c.diameter));
        } else {
            all.extend(
                out.findings
                    .iter()
                    .map(|f| lr::shared(f, &c.name, &c.nc, &c.tolerance, c.diameter)),
            );
        }
    }
    match format.as_str() {
        "brief" => {}
        "text" => all
            .iter()
            .for_each(|f| println!("{}", findings::render_text(f))),
        "markdown" => println!("{}", findings::render_markdown(&all)),
        _ => println!("{}", findings::Report::new(all).to_json()?),
    }
    Ok(clean)
}

fn real_main() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        return Err(USAGE.into());
    };
    if cmd == "multiaxis" {
        return multiaxis(rest);
    }
    if cmd == "lathe" {
        return lathe(rest);
    }
    if cmd != "run" {
        return Err(USAGE.into());
    }
    let (mut cases, mut camcraft, mut host, mut json) = (None, None, None, None);
    let (mut only, mut cl, mut sim, mut limit) = (Vec::new(), true, true, 20usize);
    let mut format = String::from("brief");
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
            "--format" => {
                format = val()?;
                if !["brief", "text", "markdown", "json"].contains(&format.as_str()) {
                    return Err(format!("--format: brief, text, markdown or json\n{USAGE}"));
                }
            }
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
    if format == "brief" {
        print!("{}", report::text(&reports, limit));
    } else {
        let mut all = Vec::new();
        for r in &reports {
            let case = file
                .case
                .iter()
                .find(|c| c.name == r.case)
                .ok_or_else(|| format!("no case {}", r.case))?;
            all.extend(report::shared(r, case, &file.tolerance));
        }
        match format.as_str() {
            "text" => {
                for f in &all {
                    println!("{}", findings::render_text(f));
                }
            }
            "markdown" => println!("{}", findings::render_markdown(&all)),
            _ => println!("{}", findings::Report::new(all).to_json()?),
        }
        for r in reports.iter().flat_map(|r| r.errors.iter()) {
            eprintln!("cl-check: error: {r}");
        }
    }
    if let Some(j) = json {
        let s = serde_json::to_string_pretty(&reports).map_err(|e| e.to_string())?;
        std::fs::write(&j, s + "\n").map_err(|e| format!("{j}: {e}"))?;
    }
    Ok(reports
        .iter()
        .all(|r| r.finding_count() == 0 && r.errors.is_empty()))
}
