//! nc-sim command line: `nc-sim <program> --machine tormach-770mx` simulates one program;
//! `nc-sim lane` runs the lane over a CamCraft checkout; `nc-sim rules` lists what the
//! facts give; `nc-sim runs` compares the owner's timed air cuts with the cycle time;
//! `nc-sim settle` compares every machine run with the simulator.
//! Provenance: our own CLI.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nc_lint::canon;
use nc_sim::compare::{Verdict, compare};
use nc_sim::lane::{self, LaneConfig};
use nc_sim::rules::Support;
use nc_sim::{Outcome, Setup, cycle_runs, lane_report, load, report, settle, simulate};

const USAGE: &str = "usage:
  nc-sim <program.nc> --machine <name|file.toml> [--facts <dir>] [--canon <file.canon>]
         [--format brief|json] [--work-offset X,Y,Z] [--start-position X,Y,Z]
         [--tool-envelope DIAMETER,LENGTH[,HOLDER_DIAMETER,HOLDER_LENGTH]]
  nc-sim lane <camcraft-checkout> --machine <name|file.toml> [--facts <dir>]
         [--lane <lane.toml>] [--canon <dir>] [--faults <faults.toml>]
         [--report <report.md>] [--label <text>]
         [--emit-faulty <dir>] [--faulty-canon <dir>]
  nc-sim lane <camcraft-checkout> --list [--lane <lane.toml>]     (the programs it selects)
  nc-sim rules --machine <name|file.toml> [--facts <dir>]
  nc-sim runs --machine <name|file.toml> [--facts <dir>] [--records <dir>]
         [--expected <expected.toml>] [--report <report.md>]
  nc-sim settle --machine <name|file.toml> [--facts <dir>] [--records <dir>]
         [--set <dir>] [--report <report.md>]

A machine name is looked up as machines/<name>.toml; facts default to data/ncfacts.
A single program exits 1 when the control would refuse it, when it needs more travel than
the machine has, or on a collision; else 3 when it is not simulated to its end, or a part
is listed as not checked (a move before G20 or G21, no move at all). The cycle time and
the collision check say for themselves what they lack; that alone does not change the
exit status. For its
collision check, --work-offset is the machine position of the program's zero (the work
offset that the control shows, tool lengths measured from the spindle nose),
--start-position the machine position of the spindle when the program starts, and
--tool-envelope the tool and holder of the job, all in the machine file's units. lane exits 1 when a
program is refused, a program has a collision finding, a difference with rs274 is not
explained, or a seeded fault is missed, and else 3 when a program is not simulated to its end
or has a part not checked. runs compares each real timed air cut in
--records (default data/machine-runs/<name>) with the cycle time in the band of
docs/decisions/121-nc-sim-cycle-runs.md, and exits 1 when one is outside it without a
cycle_time_difference, or has no estimate. A motion value whose source names a run
record that is missing, a sample or untimed is an error. settle compares every record
with nc-sim (accepted or refused, the measured peck gap) and exits 1 until each program
of --set (default lane/nc-sim-machine) has a real record that agrees or is explained
with a cited page. Run it from the repository root.";

struct Opts {
    positional: Vec<String>,
    machine: Option<String>,
    facts: PathBuf,
    canon: Option<String>,
    format: String,
    lane: Option<String>,
    faults: Option<String>,
    report: Option<String>,
    label: String,
    emit_faulty: Option<String>,
    faulty_canon: Option<String>,
    list: bool,
    records: Option<String>,
    expected: Option<String>,
    set: Option<String>,
    work_offset: Option<String>,
    start_position: Option<String>,
    tool_envelope: Option<String>,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        positional: Vec::new(),
        machine: None,
        facts: PathBuf::from("data/ncfacts"),
        canon: None,
        format: "brief".to_string(),
        lane: None,
        faults: None,
        report: None,
        label: "CamCraft checkout".to_string(),
        emit_faulty: None,
        faulty_canon: None,
        list: false,
        records: None,
        expected: None,
        set: None,
        work_offset: None,
        start_position: None,
        tool_envelope: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--machine" => o.machine = Some(val("--machine")?),
            "--facts" => o.facts = PathBuf::from(val("--facts")?),
            "--canon" => o.canon = Some(val("--canon")?),
            "--format" => o.format = val("--format")?,
            "--lane" => o.lane = Some(val("--lane")?),
            "--faults" => o.faults = Some(val("--faults")?),
            "--report" => o.report = Some(val("--report")?),
            "--label" => o.label = val("--label")?,
            "--list" => o.list = true,
            "--emit-faulty" => o.emit_faulty = Some(val("--emit-faulty")?),
            "--faulty-canon" => o.faulty_canon = Some(val("--faulty-canon")?),
            "--records" => o.records = Some(val("--records")?),
            "--expected" => o.expected = Some(val("--expected")?),
            "--set" => o.set = Some(val("--set")?),
            "--work-offset" => o.work_offset = Some(val("--work-offset")?),
            "--start-position" => o.start_position = Some(val("--start-position")?),
            "--tool-envelope" => o.tool_envelope = Some(val("--tool-envelope")?),
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ => o.positional.push(a.clone()),
        }
    }
    Ok(o)
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn machine_path(o: &Opts) -> Result<PathBuf, String> {
    let m = o.machine.as_deref().ok_or("--machine is required")?;
    Ok(if m.ends_with(".toml") {
        PathBuf::from(m)
    } else {
        Path::new("machines").join(format!("{m}.toml"))
    })
}

fn outcome_word(o: Outcome) -> &'static str {
    match o {
        Outcome::Accepted => "accepted",
        Outcome::Refused => "refused",
        Outcome::NotSimulated => "not simulated",
    }
}

/// The exit status: 1 for a failure, 3 when there is none but something was not checked.
fn status(failed: bool, incomplete: bool) -> u8 {
    match (failed, incomplete) {
        (true, _) => 1,
        (false, true) => 3,
        (false, false) => 0,
    }
}

fn single(o: &Opts) -> Result<u8, String> {
    let [file] = o.positional.as_slice() else {
        return Err("give exactly one program".to_string());
    };
    if !matches!(o.format.as_str(), "brief" | "json") {
        return Err(format!("unknown --format {} (brief or json)", o.format));
    }
    let setup = Setup::from_args(o.work_offset.as_deref(), o.tool_envelope.as_deref())?
        .with_start(o.start_position.as_deref())?;
    let (rules, machine) = load(&machine_path(o)?, &o.facts)?;
    setup.check(&machine)?;
    let run = simulate(&read(file)?, &rules, &machine);
    let collision = nc_sim::collision::check_setup(&run, &machine, &setup);
    let status = status(
        run.fails() || !collision.issues.is_empty(),
        run.incomplete(),
    );
    if o.format == "json" {
        let out = report::json_setup(&run, file, &machine, &setup)?;
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(status);
    }
    let verdict = match &o.canon {
        Some(c) => Some(compare(&run, &canon::parse(&read(c)?))),
        None => None,
    };
    let word = outcome_word(run.outcome);
    println!("{file}: {word} ({} moves)", run.moves.len());
    if let Some((line, why)) = &run.not_simulated {
        println!("  line {line}: not simulated: {why}");
    }
    for (line, why) in &run.not_checked {
        println!("  line {line}: NOT CHECKED: {why}");
    }
    for i in &run.issues {
        let src = i.source_line(file);
        println!(
            "  line {}: {}[{}] {} ({src})",
            i.line,
            if i.refusal { "refused" } else { "finding" },
            i.rule_id,
            i.what
        );
    }
    println!("  final state: {}", run.final_modal.join(" "));
    println!("  collision: {}", report::collision_line(&collision));
    if run.outcome == Outcome::Accepted {
        let ct = nc_sim::cycle_time(&run, &machine);
        println!("  cycle time: {}", report::cycle_line(&ct));
    }
    println!(
        "  assumed: work offsets and stored G28/G30 positions are zero{}",
        if setup.work_offset.is_some() {
            ", except --work-offset in the collision check"
        } else {
            " (not known to the simulator)"
        }
    );
    match verdict {
        Some(Verdict::Agree { moves }) => println!("  rs274: agrees ({moves} moves)"),
        Some(v) => println!("  rs274: {v:?}"),
        None => {}
    }
    Ok(status)
}

fn run_lane(o: &Opts) -> Result<u8, String> {
    let [checkout] = o.positional.as_slice() else {
        return Err("give the CamCraft checkout".to_string());
    };
    let cfg = LaneConfig::from_toml(&read(o.lane.as_deref().unwrap_or("lane/nc-sim-lane.toml"))?)?;
    if o.list {
        for p in lane::programs_in(Path::new(checkout), &cfg)? {
            println!("{p}");
        }
        return Ok(0);
    }
    let (rules, machine) = load(&machine_path(o)?, &o.facts)?;
    let faults = match &o.faults {
        Some(f) => lane::faults_from_toml(&read(f)?)?,
        None => Vec::new(),
    };
    let canon_dir = o.canon.as_deref().map(Path::new);
    let result = lane::run(
        Path::new(checkout),
        &cfg,
        &rules,
        &machine,
        canon_dir,
        &faults,
        o.faulty_canon.as_deref().map(Path::new),
    )?;
    if let Some(dir) = &o.emit_faulty {
        emit_faulty(Path::new(dir), &result)?;
    }
    let md = lane_report::markdown(&result, &o.label, &machine.name);
    match &o.report {
        Some(p) => std::fs::write(p, &md).map_err(|e| format!("{p}: {e}"))?,
        None => print!("{md}"),
    }
    eprintln!(
        "nc-sim lane: {} programs, {} refused, {} with a part not checked, {} with a collision, {} unexplained differences, {} seeded faults missed, {} faults where rs274 acts unexpectedly",
        result.programs.len(),
        result.refused(),
        result.incomplete(),
        result.collided(),
        result.unexplained(),
        result.missed_seeds(),
        result.reader_surprises()
    );
    Ok(status(result.failed(), result.incomplete() > 0))
}

/// Writes each faulty program as `<id>.nc` and the list `list.txt`, for the rs274 run.
fn emit_faulty(dir: &Path, lane: &lane::Lane) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut list = String::new();
    for s in &lane.seeds {
        let name = format!("{}.nc", s.fault.id);
        std::fs::write(dir.join(&name), &s.text).map_err(|e| format!("{name}: {e}"))?;
        list.push_str(&name);
        list.push('\n');
    }
    std::fs::write(dir.join("list.txt"), list).map_err(|e| format!("list.txt: {e}"))
}

/// The record folder: `--records`, else `data/machine-runs/<machine file stem>`.
fn records_dir(o: &Opts, machine: &Path) -> Result<PathBuf, String> {
    Ok(match &o.records {
        Some(r) => PathBuf::from(r),
        None => {
            let stem = machine
                .file_stem()
                .ok_or("the machine file has no name")?
                .to_string_lossy()
                .to_string();
            Path::new("data/machine-runs").join(stem)
        }
    })
}

/// Writes a report to `--report`, or prints it.
fn emit(o: &Opts, md: &str) -> Result<(), String> {
    match &o.report {
        Some(p) => std::fs::write(p, md).map_err(|e| format!("{p}: {e}")),
        None => {
            print!("{md}");
            Ok(())
        }
    }
}

/// Compares every machine run with nc-sim and lists what is left (CamCraftLabs#174).
fn run_settle(o: &Opts) -> Result<u8, String> {
    if !o.positional.is_empty() {
        return Err("settle takes no program".to_string());
    }
    let path = machine_path(o)?;
    let records = records_dir(o, &path)?;
    let set = o.set.as_deref().unwrap_or("lane/nc-sim-machine");
    let (rules, machine) = load(&path, &o.facts)?;
    let s = settle::settle(Path::new("."), &records, Path::new(set), &rules, &machine)?;
    emit(o, &settle::markdown(&s, &machine.name))?;
    eprintln!(
        "nc-sim settle: {} open, {} programs with no real record",
        s.open(),
        s.missing.len()
    );
    Ok(status(!s.settled(), false))
}

/// Compares each real timed air cut with the cycle time (CamCraftLabs#121, #178).
fn run_runs(o: &Opts) -> Result<u8, String> {
    if !o.positional.is_empty() {
        return Err("runs takes no program".to_string());
    }
    let path = machine_path(o)?;
    let records = records_dir(o, &path)?;
    let expected = o
        .expected
        .as_deref()
        .unwrap_or("lane/nc-sim-machine/expected.toml");
    let lane = cycle_runs::lane_programs(&read(expected)?)?;
    let (rules, machine) = load(&path, &o.facts)?;
    let checks = cycle_runs::check(Path::new("."), &records, &lane, &rules, &machine)?;
    emit(o, &cycle_runs::markdown(&checks, &machine.name))?;
    eprintln!(
        "nc-sim runs: {} compared, {} outside the band or not estimated, {} explained",
        checks.compared(),
        checks.failed(),
        checks.explained()
    );
    Ok(status(checks.failed() > 0, false))
}

fn run_rules(o: &Opts) -> Result<u8, String> {
    let (rules, machine) = load(&machine_path(o)?, &o.facts)?;
    println!(
        "{} ({}, {}): {} codes in the facts",
        machine.name,
        rules.control,
        rules.kind,
        rules.support.len()
    );
    for (code, s) in &rules.support {
        let name = nc_sim::interp::code_name(*code);
        match s {
            Support::Unsupported(c) => println!("  {name}: refused ({} p.{})", c.document, c.page),
            Support::Conflict(y, n) => println!(
                "  {name}: facts disagree, not simulated (p.{} against p.{})",
                y.page, n.page
            ),
            Support::Documented(_) | Support::Unknown => {}
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        None | Some("-h" | "--help") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some("lane") => parse(&args[1..]).and_then(|o| run_lane(&o)),
        Some("rules") => parse(&args[1..]).and_then(|o| run_rules(&o)),
        Some("runs") => parse(&args[1..]).and_then(|o| run_runs(&o)),
        Some("settle") => parse(&args[1..]).and_then(|o| run_settle(&o)),
        Some(_) => parse(&args).and_then(|o| single(&o)),
    };
    match result {
        Ok(status) => ExitCode::from(status),
        Err(e) => {
            eprintln!("nc-sim: {e}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
