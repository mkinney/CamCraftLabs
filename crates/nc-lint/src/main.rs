//! nc-lint command line: `lint` applies a TOML rule set to NC files;
//! `readback` compares an NC file with an external interpreter's canonical output.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use nc_lint::builtin;
use nc_lint::lane::{self, Families, Lane};
use nc_lint::lane_report;
use nc_lint::readback::{IssueKind, NoiseList, WINDOW_SEGMENTED, compare, compare_with};
use nc_lint::wire_limits::{builtin_all, is_wire_control};
use nc_lint::wire_taper::{self, Inputs, Level};
use nc_lint::{RuleSet, Severity, canon, grbl_sim, lint_report};

const USAGE: &str = "usage:
  nc-lint lint --control <name> | --rules <rules.toml> [--format brief|text|markdown|json]
               [--machine <id> --thickness <length> --setup <text>] <file.nc>...
  nc-lint --list-controls      (the built-in rule sets: id, rule count and title)
  nc-lint --list-machines      (the wire EDM machines: id, model, unit and setups)
  nc-lint readback [--noise <noise.toml>] [--tol <units>] <file.nc> <file.canon>
  nc-lint readback --grbl-blocks <blocks.txt> [--noise <noise.toml>] [--tol <units>]
                   <file.nc> <responses.txt>      (grbl-sim output instead of rs274)

  nc-lint lane <camcraft-checkout> [--families <families.toml>] [--rules-dir <dir>]
               [--faults <faults.toml>]... [--report <report.md>] [--label <text>] [--partial]
  nc-lint gen <spec.toml> [--facts-dir <dir>] [--out <rules.toml> | --check <rules.toml>]
  nc-lint drift --rules <rules.toml> [--facts-dir <dir>]
  nc-lint lane <camcraft-checkout> --list-readback|--list-grbl-sim [--families <families.toml>]

lint --machine compares the taper of a wire EDM program with the limit of that machine. It
needs the part thickness (40mm, 1.5in) and the setup fitted: `standard` (as delivered), or the
first words of a setup that --list-machines shows. docs/wire-taper-check.md.

lint exits 1 when a rule of severity error fires, and 3 when none does but a part of a program
was not checked (a macro statement, an address given twice, a word that cannot be read, CR
line ends, no block); each such part has a line \"not checked: ...\". lane exits 3 when a
program has no post family; readback exits 1 when an issue is not explained by the noise
list; lane exits 1 on an error finding or on a seeded fault that it does not catch. lane defaults: lane/families.toml,
rules/generated/. --partial lints only the families that have a file in --rules-dir. gen
writes a rule file from ncfacts claims (exit 1 with --check when the file is
stale); drift exits 1 when a claim that a rule names is gone or changed.";

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

/// The exit status when nothing failed but something was not checked.
const INCOMPLETE: u8 = 3;

/// The exit status of a check: 1 when it failed, else 3 when a part was not checked, else 0.
fn status(failed: bool, not_checked: bool) -> u8 {
    match (failed, not_checked) {
        (true, _) => 1,
        (false, true) => INCOMPLETE,
        (false, false) => 0,
    }
}

fn run_lint(args: &[String]) -> Result<u8, String> {
    let mut rules = None;
    let mut control = None;
    let mut format = "brief";
    let (mut machine, mut thickness, mut setup) = (None, None, None);
    let mut files = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--rules" => rules = Some(it.next().ok_or("--rules needs a file")?),
            "--control" => control = Some(it.next().ok_or("--control needs a name")?),
            "--format" => format = it.next().ok_or("--format needs a value")?,
            "--machine" => machine = Some(it.next().ok_or("--machine needs an id")?),
            "--thickness" => thickness = Some(it.next().ok_or("--thickness needs a length")?),
            "--setup" => setup = Some(it.next().ok_or("--setup needs a text")?),
            _ => files.push(a),
        }
    }
    if files.is_empty() {
        return Err("lint needs at least one program".into());
    }
    if !["brief", "text", "markdown", "json"].contains(&format) {
        return Err(format!("unknown --format `{format}`"));
    }
    let set = match (rules, control) {
        (Some(_), Some(_)) => return Err("use --rules or --control, not both".into()),
        (Some(r), None) => RuleSet::from_toml(&read(r)?)?,
        (None, Some(c)) => {
            let t = builtin::rules_toml(c).ok_or_else(|| {
                format!(
                    "unknown control `{c}`; one of: {}",
                    builtin::CONTROLS.join(", ")
                )
            })?;
            RuleSet::from_toml(t)?
        }
        (None, None) => return Err("--control or --rules is required".into()),
    };
    let inputs = Inputs::read(
        control.map(String::as_str),
        machine.map(String::as_str),
        thickness.map(String::as_str),
        setup.map(String::as_str),
    )?;
    let wire = inputs.machine.is_some() || is_wire_control(&set.control);
    let (mut failed, mut not_checked) = (false, false);
    let mut shared = Vec::new();
    for f in files {
        let program = read(f)?;
        let report = lint_report(&program, &set);
        for x in report.findings {
            if x.severity == Severity::Error {
                failed = true;
            }
            if format != "brief" {
                shared.push(x.to_shared(f));
                continue;
            }
            let sev = match x.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            println!(
                "{f}:{}: {sev}[{}] {} (source: {})",
                x.line, x.rule, x.message, x.source
            );
        }
        for x in &report.unchecked {
            not_checked = true;
            if format == "brief" {
                println!("{f}:{}: not checked: {}: `{}`", x.line, x.reason, x.block);
            } else {
                shared.push(x.to_shared(f));
            }
        }
        if !wire {
            continue;
        }
        let taper = wire_taper::check(&program, &inputs);
        for x in &taper.items {
            failed |= x.level == Level::Error;
            if format == "brief" {
                println!("{}", x.brief(f));
            } else {
                shared.push(x.to_shared(f));
            }
        }
        if let Some(s) = taper.summary {
            eprintln!("nc-lint: {f}: {s}");
        }
    }
    match format {
        "text" => shared
            .iter()
            .for_each(|x| print!("{}", findings::render_text(x))),
        "markdown" => print!("{}", findings::render_markdown(&shared)),
        "json" => println!("{}", findings::Report::new(shared).to_json()?),
        _ => {}
    }
    Ok(status(failed, not_checked))
}

fn run_readback(args: &[String]) -> Result<bool, String> {
    let mut noise = NoiseList::default();
    let mut tol = 0.001;
    let mut grbl_blocks = None;
    let mut files = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--noise" => {
                noise = NoiseList::from_toml(&read(it.next().ok_or("--noise needs a file")?)?)?
            }
            "--grbl-blocks" => grbl_blocks = Some(it.next().ok_or("--grbl-blocks needs a file")?),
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
    let program = read(nc)?;
    let rep = match grbl_blocks {
        None => compare(&program, &canon::parse(&read(canon_file)?), &noise, tol),
        Some(blocks) => {
            let scale = grbl_sim::unit_scale(&program);
            let run = grbl_sim::parse(&program, &read(canon_file)?, &read(blocks)?, scale);
            // Grbl keeps whole steps (4 um): allow one and a half.
            let tol = tol.max(1.5 / grbl_sim::STEPS_PER_MM * scale);
            compare_with(&program, &run, &noise, tol, WINDOW_SEGMENTED)
        }
    };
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

fn run_lane(args: &[String]) -> Result<u8, String> {
    let mut opt: BTreeMap<&str, &str> = BTreeMap::new();
    let mut checkout = None;
    let mut list_readback = false;
    let mut fault_files = Vec::new();
    let mut list_grbl_sim = false;
    let mut partial = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--list-readback" => list_readback = true,
            "--list-grbl-sim" => list_grbl_sim = true,
            "--partial" => partial = true,
            "--faults" => fault_files.push(it.next().ok_or("--faults needs a value")?),
            k @ ("--families" | "--rules-dir" | "--report" | "--label") => {
                let v = it.next().ok_or_else(|| format!("{k} needs a value"))?;
                opt.insert(k, v);
            }
            k if k.starts_with("--") => return Err(format!("unknown option {k}")),
            _ if checkout.is_none() => checkout = Some(a),
            _ => return Err(format!("unexpected argument `{a}`")),
        }
    }
    let checkout = Path::new(checkout.ok_or("lane needs a CamCraft checkout")?);
    let mut fam = Families::from_toml(&read(
        opt.get("--families").unwrap_or(&"lane/families.toml"),
    )?)?;
    fam.read_cases(checkout)?;
    if list_readback || list_grbl_sim {
        for p in fam.programs_in(checkout)? {
            let fam_of = fam.family_of(&p);
            if fam_of.is_some_and(|f| {
                if list_grbl_sim {
                    f.grbl_sim
                } else {
                    f.readback
                }
            }) {
                println!("{p}");
            }
        }
        return Ok(0);
    }
    let dir = Path::new(opt.get("--rules-dir").unwrap_or(&"rules/generated"));
    let sets = if partial {
        let sets = lane::load_rule_sets_partial(dir, &fam)?;
        fam.without_missing_sets(&sets);
        sets
    } else {
        lane::load_rule_sets(dir, &fam)?
    };
    let mut run = Lane {
        files: lane::run(checkout, &fam, &sets)?,
        seeds: Vec::new(),
    };
    let mut faults = Vec::new();
    for f in fault_files {
        faults.extend(lane::faults_from_toml(&read(f)?)?);
    }
    run.seeds = lane::seed(checkout, &fam, &sets, &faults);
    for f in &run.files {
        for x in &f.findings {
            let sev = if x.severity == Severity::Error {
                "error"
            } else {
                "warning"
            };
            println!("{}:{}: {sev}[{}] {}", f.path, x.line, x.rule, x.message);
        }
    }
    for f in run.files.iter().filter(|f| !f.mapped) {
        println!("{}: not mapped to a post family, not linted", f.path);
    }
    run.unchecked_lines().for_each(|l| println!("{l}"));
    for s in run.seeds.iter().filter(|s| !s.caught) {
        println!(
            "seeded fault not caught: {} in {}: {}",
            s.fault.rule, s.fault.file, s.detail
        );
    }
    let label = opt
        .get("--label")
        .copied()
        .unwrap_or("(unlabelled checkout)");
    if let Some(r) = opt.get("--report") {
        std::fs::write(r, lane_report::render(&run, label)).map_err(|e| format!("{r}: {e}"))?;
    }
    println!(
        "lane: {}: {} programs, {} linted, {} errors, {} warnings, {} of {} seeded faults caught",
        run.result(),
        run.files.len(),
        run.files.iter().filter(|f| f.rules.is_some()).count(),
        run.errors(),
        run.warnings(),
        run.seeds.iter().filter(|s| s.caught).count(),
        run.seeds.len()
    );
    Ok(status(run.failed(), run.incomplete()))
}

/// Prints one line for each built-in rule set: id, rule count and title.
fn list_controls() -> Result<bool, String> {
    for c in builtin::CONTROLS {
        let set = RuleSet::from_toml(builtin::rules_toml(c).unwrap_or_default())?;
        println!("{c}\t{} rules\t{}", set.rules.len(), set.title);
    }
    Ok(false)
}

/// Prints one line for each wire EDM machine: id, model, unit and the setups it knows.
fn list_machines() -> Result<bool, String> {
    for (id, m) in builtin_all()? {
        let mut setups = vec!["standard".to_string()];
        setups.extend(wire_taper::setups(&m));
        println!("{id}\t{}\t{}\t{}", m.model, m.units, setups.join(" | "));
    }
    Ok(false)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--list-controls") => list_controls().map(u8::from),
        Some("--list-machines") => list_machines().map(u8::from),
        Some("lint") => run_lint(&args[1..]),
        Some("readback") => run_readback(&args[1..]).map(u8::from),
        Some("lane") => run_lane(&args[1..]),
        Some("gen") => nc_lint::generate::run_gen(&args[1..]).map(u8::from),
        Some("drift") => nc_lint::generate::run_drift(&args[1..]).map(u8::from),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("nc-lint: {e}");
            ExitCode::from(2)
        }
    }
}
