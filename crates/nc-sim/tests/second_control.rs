//! The second control from data only (CamCraftLabs#177, step 5 of CamCraftLabs#121):
//! LinuxCNC, from `data/ncfacts/linuxcnc.jsonl` and `machines/linuxcnc-3axis.toml`, run by
//! the same engine as the 770MX. The engine names no control, the second control needs
//! only its two files, and a missing fact gives "not simulated".

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use nc_sim::{Machine, MoveKind, Outcome, Rules, Run, cycle_time, load, simulate};

const CONTROL: &str = "linuxcnc";
const MACHINE: &str = "linuxcnc-3axis";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A folder of its own under the temp dir (tests run in parallel).
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nc-sim-second-control-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("facts")).expect("scratch dir");
    dir
}

/// The second control's two files copied alone into `dir`, the fact file filtered by `keep`.
fn copy_only_its_files(dir: &Path, keep: impl Fn(&str) -> bool) -> PathBuf {
    let facts = std::fs::read_to_string(root().join(format!("data/ncfacts/{CONTROL}.jsonl")))
        .expect("linuxcnc facts");
    let kept: String = facts
        .lines()
        .filter(|l| keep(l))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(dir.join(format!("facts/{CONTROL}.jsonl")), kept).expect("write facts");
    let machine = dir.join(format!("{MACHINE}.toml"));
    std::fs::copy(root().join(format!("machines/{MACHINE}.toml")), &machine)
        .expect("copy machine file");
    machine
}

fn second() -> (Rules, Machine) {
    load(
        &root().join(format!("machines/{MACHINE}.toml")),
        &root().join("data/ncfacts"),
    )
    .expect("the LinuxCNC rules load from data/ncfacts")
}

/// A program preamble in mm: XY plane, absolute, a tool loaded, spindle on, blending set.
const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nT1 M6\nG43 H1\nS8000 M3\nG64 P0.01\n";

const PART: &str = "G0 X10 Y10\nG0 Z5\nG1 Z-1 F300\nG1 X50\nG2 X60 Y20 I0 J10\nG1 Y40\nG4 P0.5\n\
     G81 X20 Y20 Z-5 R2 F200\nG73 X30 Y20 Z-4 R2 Q1.5\nG80\nG0 Z50\nM5";

fn run_with(rules: &Rules, machine: &Machine, body: &str) -> Run {
    simulate(&format!("{HEAD}{body}\nM30\n"), rules, machine)
}

fn run(body: &str) -> Run {
    let (rules, machine) = second();
    run_with(&rules, &machine, body)
}

fn refusal(run: &Run) -> Option<&nc_sim::Issue> {
    run.issues.iter().find(|i| i.refusal)
}

#[test]
fn the_second_control_runs_from_its_fact_file_and_machine_file_alone() {
    let dir = scratch("alone");
    let machine_file = copy_only_its_files(&dir, |_| true);
    let (rules, machine) = load(&machine_file, &dir.join("facts")).expect("loads from data");
    assert_eq!(rules.control, CONTROL);
    assert_eq!(rules.kind, "mill");
    assert_eq!(machine.units, "mm");
    let r = run_with(&rules, &machine, PART);
    assert_eq!(r.outcome, Outcome::Accepted, "{:?}", r.issues);
    assert_eq!(r.not_simulated, None);
    assert!(r.moves.len() > 10, "{} moves", r.moves.len());
    assert!(r.final_modal.iter().any(|m| m == "units=G21"));
    // The same run as with the whole fact folder: nothing else is read.
    let whole = run(PART);
    assert_eq!(whole.moves, r.moves);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every control in `data/ncfacts` and every machine in `machines/`, by its file name.
fn data_names() -> Vec<String> {
    let mut names = Vec::new();
    for (dir, ext) in [("data/ncfacts", "jsonl"), ("machines", "toml")] {
        for e in std::fs::read_dir(root().join(dir)).expect("data folder") {
            let p = e.expect("entry").path();
            if p.extension().and_then(|x| x.to_str()) == Some(ext)
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
            {
                names.push(stem.to_string());
            }
        }
    }
    names
}

#[test]
fn the_engine_names_no_control_and_no_machine() {
    let names = data_names();
    assert!(names.iter().any(|n| n == CONTROL) && names.iter().any(|n| n == MACHINE));
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = 0;
    for e in std::fs::read_dir(&src).expect("src") {
        let path = e.expect("entry").path();
        if path.extension().and_then(|x| x.to_str()) != Some("rs") {
            continue;
        }
        files += 1;
        let text = std::fs::read_to_string(&path).expect("source file");
        for (i, line) in text.lines().enumerate() {
            // Code only: comments may name the first machine as an example.
            let code = line.split("//").next().unwrap_or("").to_ascii_lowercase();
            for n in &names {
                assert!(
                    !code.contains(n.as_str()),
                    "{}:{}: the engine names `{n}`: {line}",
                    path.display(),
                    i + 1
                );
            }
        }
    }
    assert!(files > 10, "read the engine sources ({files} files)");
}

#[test]
fn a_refusal_cites_the_linuxcnc_manual() {
    // G83 needs Q by the LinuxCNC facts (requires_word, PDF p.971).
    let r = run("G0 X0 Y0 Z5\nG83 X10 Y10 Z-5 R2 F200");
    assert_eq!(r.outcome, Outcome::Refused);
    let i = refusal(&r).expect("a refusal");
    assert_eq!(i.rule_id, "NS-WORD-MISSING");
    let cite = i.cite.as_ref().expect("cited");
    assert_eq!(cite.document, "LinuxCNC Documentation (PDF)");
    assert_eq!(cite.page, 971);
    assert!(cite.fact.starts_with("linuxcnc/G83/"), "{}", cite.fact);
}

#[test]
fn the_same_program_follows_each_controls_facts() {
    // PathPilot documents G54.1; the LinuxCNC facts do not mention it.
    let body = "G54.1 P1\nG0 X1 Y1 Z1";
    let pathpilot = common::run(body);
    assert_eq!(
        pathpilot.outcome,
        Outcome::Accepted,
        "{:?}",
        pathpilot.issues
    );
    let linuxcnc = run(body);
    assert_eq!(linuxcnc.outcome, Outcome::NotSimulated);
    let (line, why) = linuxcnc.not_simulated.expect("a reason");
    assert_eq!(line, 6);
    assert!(why.contains("G54.1"), "{why}");
}

#[test]
fn a_missing_fact_gives_not_simulated_never_a_guess() {
    let body = "G0 X0 Y0 Z5\nG81 X10 Y10 Z-5 R2 F200\nG80";
    assert_eq!(run(body).outcome, Outcome::Accepted);
    // The same control with every G81 fact taken out of its fact file.
    let dir = scratch("missing");
    let machine_file = copy_only_its_files(&dir, |l| !l.contains("\"subject\":\"G81"));
    let (rules, machine) = load(&machine_file, &dir.join("facts")).expect("loads");
    let r = run_with(&rules, &machine, body);
    assert_eq!(r.outcome, Outcome::NotSimulated, "{:?}", r.issues);
    let (_, why) = r.not_simulated.as_ref().expect("a reason");
    assert!(why.contains("G81"), "{why}");
    assert!(refusal(&r).is_none(), "an unknown code is not refused");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cycle_time_names_the_values_this_machine_file_does_not_give() {
    let (rules, machine) = second();
    let r = run_with(&rules, &machine, PART);
    let ct = cycle_time(&r, &machine);
    assert_eq!(ct.seconds, None);
    let why = ct.not_simulated.join("; ");
    for name in [
        "motion.accel.x",
        "motion.accel.z",
        "motion.tool_change_s",
        "motion.spindle_start_s",
    ] {
        assert!(why.contains(name), "{name} in: {why}");
    }
    assert!(ct.lower_bound_s.is_some_and(|s| s > 0.0), "{ct:?}");
    // The G4 dwell is in seconds by the LinuxCNC fact (PDF p.937).
    assert!(
        ct.params
            .iter()
            .any(|p| p.ncfact.as_deref() == Some("linuxcnc/G4 P/unit_of") && p.page == Some(937)),
        "{:?}",
        ct.params
    );
}

#[test]
fn the_g73_rise_is_the_machine_file_gap_in_mm() {
    let (_, machine) = second();
    assert!((machine.cycles.peck_clearance - 0.254).abs() < 1e-12);
    // From R2 in pecks of 2: down to 0, up by the gap, down to -2, up by the gap, to -4.
    let r = run("G0 X0 Y0 Z5\nG73 X10 Y10 Z-4 R2 Q2 F200");
    assert_eq!(r.outcome, Outcome::Accepted, "{:?}", r.issues);
    let zs: Vec<f64> = r
        .moves
        .iter()
        .filter(|m| m.kind == MoveKind::Traverse)
        .map(|m| m.end[2])
        .collect();
    assert!(zs.iter().any(|z| (z - 0.254).abs() < 1e-9), "{zs:?}");
    assert!(
        zs.iter().any(|z| (z - (-2.0 + 0.254)).abs() < 1e-9),
        "{zs:?}"
    );
}

#[test]
fn a_peck_cycle_without_q_is_not_simulated_where_the_facts_do_not_require_q() {
    // The LinuxCNC facts do not make Q a required word of G73; the run must end.
    let r = run("G0 X0 Y0 Z5\nG73 X10 Y10 Z-4 R2 F200");
    assert_eq!(r.outcome, Outcome::NotSimulated, "{:?}", r.issues);
    let (line, why) = r.not_simulated.expect("a reason");
    assert_eq!(line, 7);
    assert!(why.contains("without Q"), "{why}");
    // PathPilot's facts require Q: still a refusal there.
    let pp = common::run("G0 X0 Y0 Z1\nG73 X1 Y1 Z-0.1 R0.1 F10");
    assert_eq!(common::refusal(&pp), Some("NS-WORD-MISSING"));
}

#[test]
fn the_machine_limits_come_from_the_machine_file() {
    let (_, machine) = second();
    // Over the feed maximum (1500 mm/min) and the spindle maximum (24000 rpm): findings.
    let r = run("G0 X0 Y0 Z5\nG1 X10 F2000\nS30000\nG1 X20");
    assert_eq!(r.outcome, Outcome::Accepted, "{:?}", r.issues);
    let ids: Vec<&str> = r.issues.iter().map(|i| i.rule_id.as_str()).collect();
    assert!(ids.contains(&"NS-FEED-MAX"), "{ids:?}");
    assert!(ids.contains(&"NS-RPM-MAX"), "{ids:?}");
    assert_eq!(machine.feed.max_per_min, 1500.0);
    // A program span over the Z travel (100 mm).
    let r = run("G0 X0 Y0 Z60\nG1 Z-60 F300");
    assert!(
        r.issues.iter().any(|i| i.rule_id == "NS-TRAVEL"),
        "{:?}",
        r.issues
    );
}

#[test]
fn the_cli_finds_the_second_machine_by_its_name() {
    let dir = scratch("cli");
    let program = dir.join("part.nc");
    std::fs::write(&program, format!("{HEAD}{PART}\nM30\n")).expect("program");
    let out = Command::new(env!("CARGO_BIN_EXE_nc-sim"))
        .current_dir(root())
        .arg(&program)
        .args(["--machine", MACHINE])
        .output()
        .expect("run nc-sim");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains(": accepted ("), "{text}");
    assert!(text.contains("cycle time: not simulated"), "{text}");
    let rules = Command::new(env!("CARGO_BIN_EXE_nc-sim"))
        .current_dir(root())
        .args(["rules", "--machine", MACHINE])
        .output()
        .expect("run nc-sim rules");
    let text = String::from_utf8_lossy(&rules.stdout);
    assert!(rules.status.success(), "{text}");
    assert!(
        text.starts_with("LinuxCNC 3-axis mill (linuxcnc, mill): "),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
