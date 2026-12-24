//! cl-check CLI: runs the gouge and stock checks of the cases in a cases
//! file and writes the findings as JSON and text. Source: our own design.

mod outcome;

use std::process::ExitCode;

use cl_check::NO_MOVES;
use cl_check::case::CaseFile;
use cl_check::report;
use cl_check::run::{self, Options};
use outcome::{Outcome, not_checked};

const USAGE: &str =
    "usage: cl-check run --cases <cases.toml> --camcraft <checkout> --host <ssh-host|local>
                    [--case <name>]... [--no-cl] [--no-sim] [--json <file>] [--limit <n>]
                    [--format brief|text|markdown|json]
       cl-check multiaxis --case <case.toml> [--limit <n>] [--format brief|text|markdown|json]
       cl-check multiaxis-catalog --cases <catalog.toml> --checkout <camcraft-checkout>
                    [--triage <triage.toml>] [--limit <n>]
       cl-check lathe --case <case.toml>... [--camcraft <checkout>] [--limit <n>]
                    [--format brief|text|markdown|json]

lathe checks a 2-axis turning program in pure Rust (no containers): the insert
shape against the turned profile of the part (gouge, rapid gouge, leftover).
A case path that begins with camcraft: is read from the --camcraft checkout.

multiaxis checks a simultaneous 4/5-axis program in pure Rust (no containers):
gouge of the flutes against the part mesh, and the holder and fixtures against
the part, the stock and the tool. The case file names the machine (.mch), the
program, the part mesh, the tool and the fixtures (crates/camcraft-clcheck/
cases/ for the sample case).

multiaxis-catalog runs CamCraft's own multi-axis catalog cases (the tool, the
holder and the spindle body come from the .camproj) through the check, from a
CamCraft checkout (--checkout), and triages every finding against a triage
file: exit 1 when a finding is untriaged or a triage entry is stale. Without
--triage, any finding fails the run (as the other subcommands do).

Runs, per case: the drop-cutter check of the posted NC program, the same
check of CamCraft's CL moves (--no-cl skips that oracle run; an indexed case
still reads the CL axes for the posted-axis comparison), and the CAMotics
cut-stock check (--no-sim skips it). The containers must be up
(pilot/clcheck/containers.sh).
Prints the brief report (the default), or with --format each finding in the
shared form (what, why, severity, suggestions, rule id) as text, Markdown or
JSON; --json also writes the JSON report.

Exit status: 0 no finding, 1 a finding (for run and multiaxis-catalog also an
error in a case), 2 a usage or data error, 3 no finding, but multiaxis or lathe
did not check the program or a part of it: the program was refused, no move was
read, or an operation or a threading move was left out.";

fn main() -> ExitCode {
    match real_main() {
        Ok(Outcome::Clean) => ExitCode::SUCCESS,
        Ok(Outcome::Found) => ExitCode::from(1),
        Ok(Outcome::Unchecked) => ExitCode::from(3),
        Err(e) => {
            eprintln!("cl-check: {e}");
            ExitCode::from(2)
        }
    }
}

/// `cl-check multiaxis`: one case file, no containers.
fn multiaxis(args: &[String]) -> Result<Outcome, String> {
    use camcraft_clcheck::error::Error;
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
    let brief = format == "brief";
    let (c, out) = match case::run_file(std::path::Path::new(&path)) {
        Ok(ran) => ran,
        Err(Error::Program(why)) => {
            not_checked(brief, &path, &why);
            return Ok(Outcome::Unchecked);
        }
        Err(e) => return Err(e.to_string()),
    };
    if brief {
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
    if out.stats.moves == 0 {
        not_checked(brief, &c.name, NO_MOVES);
        return Ok(Outcome::Unchecked);
    }
    Ok(Outcome::clean_if(out.findings.is_empty()))
}

/// `cl-check multiaxis-catalog`: CamCraft's own catalog cases, run through the
/// multi-axis check with their part meshes, every finding triaged
/// (CamCraftLabs#23, #95).
fn multiaxis_catalog(args: &[String]) -> Result<Outcome, String> {
    use cl_check::multiaxis::{catalog, report as ma};
    let (mut cases, mut checkout, mut triage, mut limit) = (None, None, None, 20usize);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value\n{USAGE}"))
        };
        match a.as_str() {
            "--cases" => cases = Some(val()?),
            "--checkout" => checkout = Some(val()?),
            "--triage" => triage = Some(val()?),
            "--limit" => limit = val()?.parse().map_err(|e| format!("--limit: {e}"))?,
            _ => return Err(format!("unknown argument {a}\n{USAGE}")),
        }
    }
    let (Some(cases), Some(checkout)) = (cases, checkout) else {
        return Err(USAGE.into());
    };
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let cat = catalog::Catalog::parse(&read(&cases)?).map_err(|e| e.to_string())?;
    let tri = match triage {
        Some(t) => Some(catalog::Triage::parse(&read(&t)?).map_err(|e| e.to_string())?),
        None => None,
    };
    let root = std::path::Path::new(&checkout);
    let mut ok = true;
    for c in &cat.cases {
        eprintln!("cl-check: {}", c.name);
        let out = match catalog::run(root, c) {
            Ok(out) => out,
            Err(e) => {
                eprintln!("cl-check: error: {e}");
                ok = false;
                continue;
            }
        };
        print!("{}", ma::text(&c.name, &out, limit));
        if out.stats.moves == 0 {
            not_checked(true, &c.name, NO_MOVES);
            ok = false;
        }
        match &tri {
            Some(t) => {
                let (untriaged, stale) = t.split(&c.name, &out.findings);
                for f in &untriaged {
                    println!(
                        "  untriaged: {:?} on {} at line {} ({}): {} against {}, depth {:.3}",
                        f.kind,
                        f.op,
                        f.line,
                        if f.rapid { "rapid" } else { "feed" },
                        f.piece,
                        f.obstacle,
                        f.depth
                    );
                }
                for e in &stale {
                    println!(
                        "  stale triage entry ({} on {}): {}",
                        e.kind, e.piece, e.reason
                    );
                }
                ok &= untriaged.is_empty() && stale.is_empty();
            }
            None => ok &= out.findings.is_empty(),
        }
    }
    Ok(Outcome::clean_if(ok))
}

/// `cl-check lathe`: one or more lathe case files, no containers.
fn lathe(args: &[String]) -> Result<Outcome, String> {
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
    let (mut all, mut outcome) = (Vec::new(), Outcome::Clean);
    let brief = format == "brief";
    for p in &paths {
        let (c, out) = case::run_file(std::path::Path::new(p), camcraft.as_deref())?;
        let out = match out {
            Ok(out) => out,
            Err(why) => {
                not_checked(brief, &c.name, &why);
                outcome = outcome.and(Outcome::Unchecked);
                continue;
            }
        };
        outcome = outcome.and(Outcome::clean_if(out.findings.is_empty()));
        if out.stats.moves == 0 {
            not_checked(brief, &c.name, NO_MOVES);
        }
        if out.stats.moves == 0 || out.incomplete {
            outcome = outcome.and(Outcome::Unchecked);
        }
        if brief {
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
    Ok(outcome)
}

fn real_main() -> Result<Outcome, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        return Err(USAGE.into());
    };
    if cmd == "multiaxis" {
        return multiaxis(rest);
    }
    if cmd == "multiaxis-catalog" {
        return multiaxis_catalog(rest);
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
        for n in report::notes(&reports) {
            eprintln!("cl-check: note: {n}");
        }
    }
    if let Some(j) = json {
        let s = serde_json::to_string_pretty(&reports).map_err(|e| e.to_string())?;
        std::fs::write(&j, s + "\n").map_err(|e| format!("{j}: {e}"))?;
    }
    let clean = |r: &report::CaseReport| r.finding_count() == 0 && r.errors.is_empty();
    Ok(Outcome::clean_if(reports.iter().all(clean)))
}
