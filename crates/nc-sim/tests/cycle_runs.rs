//! Cycle time against the owner's timed air cuts (CamCraftLabs#121, #178). The harness is
//! always run; until real records exist it says so and compares nothing. The same
//! comparison is the `nc-sim runs` command, tested here on a fake record folder.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use nc_sim::cycle_runs::{self, TOLERANCE, Verdict, difference};
use nc_sim::{Machine, Rules, cycle_time, load, simulate};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lane_programs() -> cycle_runs::LanePrograms {
    let text = std::fs::read_to_string(root().join("lane/nc-sim-machine/expected.toml"))
        .expect("expected.toml");
    cycle_runs::lane_programs(&text).expect("expected.toml parses")
}

fn air_cut_programs() -> BTreeSet<String> {
    lane_programs().air
}

#[test]
fn the_comparison_catches_a_missing_estimate_and_a_run_outside_the_band() {
    assert_eq!(difference(Some(10.5), Some(10.0), TOLERANCE), None);
    assert_eq!(difference(Some(9.0), Some(10.0), TOLERANCE), None);
    assert!(difference(None, Some(10.0), TOLERANCE).is_some());
    assert!(difference(Some(11.2), Some(10.0), TOLERANCE).is_some());
    assert!(difference(Some(8.9), Some(10.0), TOLERANCE).is_some());
    assert!(difference(Some(10.0), Some(0.0), TOLERANCE).is_some());
}

#[test]
fn a_real_air_cut_record_with_no_cycle_time_fails_instead_of_being_skipped() {
    let why = difference(Some(10.0), None, TOLERANCE).expect("a missing time is reported");
    assert!(why.contains("no cycle_time_s"), "{why}");
}

#[test]
fn the_air_cuts_are_the_nine_programs_that_expected_toml_marks() {
    let air = air_cut_programs();
    assert_eq!(air.len(), 9, "{air:?}");
    assert!(air.contains("02-x-travel.nc"));
    assert!(!air.contains("10-part-a-square-pocket.nc"));
    assert!(cycle_runs::air_cut_programs("[[program]]\nfile = \"a.nc\"\n").is_err());
}

#[test]
fn each_real_air_cut_record_is_compared_within_the_stated_tolerance() {
    let (rules, machine) = common::rules_and_machine();
    let checks = cycle_runs::check(
        &root(),
        &root().join("data/machine-runs/tormach-770mx"),
        &lane_programs(),
        &rules,
        &machine,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    for c in &checks.checks {
        if let Verdict::Fails { why, .. } = &c.verdict {
            panic!(
                "{}: {why}. Explain the run in its record or change a motion calibration value with this record as its source (CamCraftLabs#178).",
                c.record
            );
        }
    }
    if checks.compared() == 0 {
        eprintln!(
            "no real air-cut records yet: CamCraftLabs#173 owns the owner's timed runs, so this harness compared nothing"
        );
    } else {
        println!(
            "compared {} real air-cut records within ±{:.0}%",
            checks.compared(),
            TOLERANCE * 100.0
        );
    }
}

// A fake repository: the motion test mill (every motion value present), two air cuts,
// one part program, and a record folder.

const AIR: &str = "G20 G17 G90 G94\nT1 M6\nS3000 M3\nG61\nG0 X1 Y1\nG1 Z0.5 F30\nG0 Z2\nM30\n";
const REFUSED: &str = "G20 G17 G90 G94\nT1 M6\nS3000 M3\nG61\nG0\nM30\n";
const EXPECTED: &str = "[[program]]\nfile = \"01-air.nc\"\nair = true\n\n\
[[program]]\nfile = \"02-refused.nc\"\nair = true\n\n\
[[program]]\nfile = \"03-part.nc\"\nair = false\n";

fn test_mill() -> (Rules, Machine) {
    load(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/motion-test-mill.toml"),
        &root().join("data/ncfacts"),
    )
    .expect("the motion test mill loads")
}

fn record(program: &str, time: Option<f64>, sample: bool) -> String {
    let mut r = String::new();
    if sample {
        r.push_str("sample = true\n");
    }
    r.push_str(&format!(
        "date = \"2026-12-10\"\npathpilot_version = \"test\"\nprogram = \"lane/nc-sim-machine/{program}\"\n"
    ));
    match time {
        Some(t) => r.push_str(&format!(
            "result = \"accepted\"\ncycle_time_s = {t}\ncycle_time_source = \"stopwatch\"\n\
             feed_override_percent = 100\nmaxvel_override_percent = 100\n"
        )),
        None => r.push_str("result = \"refused\"\nalarm_text = \"test alarm\"\n"),
    }
    r
}

/// Builds the fake repository; `records` are (file name, text).
fn fake_repo(name: &str, records: &[(&str, String)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nc-sim-cycle-runs-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let lane = d.join("lane/nc-sim-machine");
    let runs = d.join("data/machine-runs/test-mill");
    std::fs::create_dir_all(&lane).expect("lane dir");
    std::fs::create_dir_all(&runs).expect("runs dir");
    std::fs::write(lane.join("expected.toml"), EXPECTED).expect("expected");
    std::fs::write(lane.join("01-air.nc"), AIR).expect("air");
    std::fs::write(lane.join("02-refused.nc"), REFUSED).expect("refused");
    std::fs::write(lane.join("03-part.nc"), AIR).expect("part");
    for (file, text) in records {
        std::fs::write(runs.join(file), text).expect("record");
    }
    d
}

fn estimate() -> f64 {
    let (rules, machine) = test_mill();
    let run = simulate(AIR, &rules, &machine);
    cycle_time(&run, &machine)
        .seconds
        .expect("the test mill gives an estimate")
}

fn check_repo(repo: &Path, machine: &Machine, rules: &Rules) -> cycle_runs::RunChecks {
    let expected =
        std::fs::read_to_string(repo.join("lane/nc-sim-machine/expected.toml")).expect("expected");
    let lane = cycle_runs::lane_programs(&expected).expect("lane");
    cycle_runs::check(
        repo,
        &repo.join("data/machine-runs/test-mill"),
        &lane,
        rules,
        machine,
    )
    .expect("check")
}

#[test]
fn a_run_inside_the_band_passes_and_one_outside_fails_with_both_times() {
    let sim = estimate();
    let repo = fake_repo(
        "band",
        &[
            (
                "a-inside.toml",
                record("01-air.nc", Some(sim * 1.05), false),
            ),
            (
                "b-outside.toml",
                record("01-air.nc", Some(sim * 1.25), false),
            ),
        ],
    );
    let (rules, machine) = test_mill();
    let checks = check_repo(&repo, &machine, &rules);
    assert_eq!(checks.compared(), 2);
    assert_eq!(checks.failed(), 1);
    assert!(matches!(checks.checks[0].verdict, Verdict::Within { .. }));
    let Verdict::Fails {
        sim: s,
        measured,
        why,
    } = &checks.checks[1].verdict
    else {
        panic!("{:?}", checks.checks[1]);
    };
    assert_eq!(*s, Some(sim));
    assert_eq!(*measured, Some(sim * 1.25));
    assert!(why.contains("outside the ±10% band"), "{why}");
    let md = cycle_runs::markdown(&checks, &machine.name);
    assert!(
        md.contains("| a-inside.toml |") && md.contains("within (-4.8%)"),
        "{md}"
    );
    assert!(md.contains("**fails**"), "{md}");
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn samples_part_programs_and_refused_programs_are_not_compared() {
    let repo = fake_repo(
        "skips",
        &[
            ("a-sample.toml", record("01-air.nc", Some(1.0), true)),
            ("b-part.toml", record("03-part.nc", Some(1.0), false)),
            ("c-refused.toml", record("02-refused.nc", None, false)),
        ],
    );
    let (rules, machine) = test_mill();
    let checks = check_repo(&repo, &machine, &rules);
    assert_eq!((checks.samples, checks.not_air), (1, 1));
    assert_eq!(checks.compared(), 0);
    assert_eq!(checks.failed(), 0);
    assert!(
        matches!(&checks.checks[0].verdict, Verdict::NotCompared(w) if w.contains("refuses")),
        "{:?}",
        checks.checks
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn on_a_machine_with_no_accelerations_a_real_run_fails_and_names_the_missing_values() {
    let repo = fake_repo(
        "770mx",
        &[("a.toml", record("01-air.nc", Some(10.0), false))],
    );
    let (rules, machine) = common::rules_and_machine();
    let checks = check_repo(&repo, &machine, &rules);
    let Verdict::Fails { sim, why, .. } = &checks.checks[0].verdict else {
        panic!("{:?}", checks.checks);
    };
    assert_eq!(*sim, None);
    assert!(
        why.contains("no cycle time") && why.contains("motion.accel.x"),
        "{why}"
    );
    assert!(why.contains("at least"), "the lower bound is shown: {why}");
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn a_record_that_does_not_parse_is_an_error_with_its_name() {
    let repo = fake_repo("bad", &[("bad.toml", "date = \"x\"\n".to_string())]);
    let (rules, machine) = test_mill();
    let expected = cycle_runs::lane_programs(EXPECTED).expect("lane");
    let e = cycle_runs::check(
        &repo,
        &repo.join("data/machine-runs/test-mill"),
        &expected,
        &rules,
        &machine,
    )
    .expect_err("a broken record");
    assert!(e.starts_with("bad.toml"), "{e}");
    let _ = std::fs::remove_dir_all(&repo);
}

// CamCraftLabs#178 done-means 1 says "each air-cut record": a real record of a program
// that expected.toml does not list must not be skipped as if it cut a part.
#[test]
fn a_real_record_of_a_program_expected_toml_does_not_list_is_an_error_not_skipped() {
    let repo = fake_repo(
        "unlisted",
        &[("a.toml", record("04-unlisted.nc", Some(1.0), false))],
    );
    std::fs::write(repo.join("lane/nc-sim-machine/04-unlisted.nc"), AIR).expect("program");
    let (rules, machine) = test_mill();
    let lane = cycle_runs::lane_programs(EXPECTED).expect("lane");
    assert!(lane.part.contains("03-part.nc") && !lane.air.contains("03-part.nc"));
    let e = cycle_runs::check(
        &repo,
        &repo.join("data/machine-runs/test-mill"),
        &lane,
        &rules,
        &machine,
    )
    .expect_err("an unlisted program");
    assert!(
        e.starts_with("a.toml") && e.contains("04-unlisted.nc") && e.contains("expected.toml"),
        "{e}"
    );
    // A sample of an unlisted program is still only a format example.
    let sample = fake_repo(
        "unlisted-sample",
        &[("a.toml", record("04-unlisted.nc", Some(1.0), true))],
    );
    let ok = cycle_runs::check(
        &sample,
        &sample.join("data/machine-runs/test-mill"),
        &lane,
        &rules,
        &machine,
    )
    .expect("a sample is skipped");
    assert_eq!(ok.samples, 1);
    let out = runs_cli(&repo);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_ne!(
        out.status.code(),
        Some(0),
        "the command does not pass: {err}"
    );
    assert!(err.contains("04-unlisted.nc"), "{err}");
    let _ = std::fs::remove_dir_all(&repo);
    let _ = std::fs::remove_dir_all(&sample);
}

fn runs_cli(repo: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nc-sim"))
        .current_dir(repo)
        .arg("runs")
        .arg("--machine")
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/motion-test-mill.toml"))
        .arg("--records")
        .arg("data/machine-runs/test-mill")
        .arg("--facts")
        .arg(root().join("data/ncfacts"))
        .output()
        .expect("run nc-sim runs")
}

#[test]
fn the_runs_command_exits_1_on_a_run_outside_the_band_and_0_inside_it() {
    let sim = estimate();
    let inside = fake_repo(
        "cli-in",
        &[("a.toml", record("01-air.nc", Some(sim), false))],
    );
    let out = runs_cli(&inside);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        text.contains("- compared: 1; outside the band or not estimated: 0"),
        "{text}"
    );

    let outside = fake_repo(
        "cli-out",
        &[("a.toml", record("01-air.nc", Some(sim * 2.0), false))],
    );
    let out = runs_cli(&outside);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let _ = std::fs::remove_dir_all(&inside);
    let _ = std::fs::remove_dir_all(&outside);
}

#[test]
fn the_runs_command_reads_the_770mx_records_by_default() {
    let out = Command::new(env!("CARGO_BIN_EXE_nc-sim"))
        .current_dir(root())
        .args(["runs", "--machine", "tormach-770mx"])
        .output()
        .expect("run nc-sim runs");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.starts_with("# Cycle time against the timed air cuts: "),
        "{text}"
    );
    assert!(text.contains("Band: ±10%"), "{text}");
    assert!(text.contains("skipped: 2 sample records"), "{text}");
    let (rules, machine) = common::rules_and_machine();
    let checks = cycle_runs::check(
        &root(),
        &root().join("data/machine-runs/tormach-770mx"),
        &lane_programs(),
        &rules,
        &machine,
    )
    .expect("check");
    // A real record of a program that nc-sim refuses has a row but is not compared.
    assert_eq!(
        text.contains("No real air-cut record yet"),
        checks.checks.is_empty(),
        "{text}"
    );
    let ok = checks.failed() == 0;
    assert_eq!(out.status.code(), Some(if ok { 0 } else { 1 }), "{text}");
}
