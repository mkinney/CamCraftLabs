//! CamCraftLabs#178 done-means 3: a timed air cut outside the band is either explained in
//! its record (`cycle_time_difference`), or a motion calibration value changes with the
//! run as its source, and that source must be a real, timed record. Tested on a fake
//! repository with the motion test mill (every motion value present).

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use nc_sim::cycle_runs::{self, Citation, Verdict};
use nc_sim::run_record::RunRecord;
use nc_sim::{Machine, Rules, cycle_time, load, simulate};

const AIR: &str = "G20 G17 G90 G94\nT1 M6\nS3000 M3\nG61\nG0 X1 Y1\nG1 Z0.5 F30\nG0 Z2\nM30\n";
const EXPECTED: &str = "[[program]]\nfile = \"01-air.nc\"\nair = true\n";
const RUNS: &str = "data/machine-runs/test-mill";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn facts() -> PathBuf {
    root().join("data/ncfacts")
}

fn mill_text() -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/motion-test-mill.toml"),
    )
    .expect("the motion test mill")
}

/// A timed accepted record of the air cut; `explained` fills `cycle_time_difference`.
fn record(time: f64, explained: &str, sample: bool) -> String {
    let mut r = String::new();
    if sample {
        r.push_str("sample = true\n");
    }
    r.push_str(&format!(
        "date = \"2026-12-10\"\npathpilot_version = \"test\"\nprogram = \"lane/nc-sim-machine/01-air.nc\"\n\
         result = \"accepted\"\ncycle_time_s = {time}\ncycle_time_source = \"stopwatch\"\n\
         feed_override_percent = 100\nmaxvel_override_percent = 100\n"
    ));
    if !explained.is_empty() {
        r.push_str(&format!("cycle_time_difference = \"{explained}\"\n"));
    }
    r
}

/// A fake repository with the air cut, the given records and a machine file whose
/// `motion.accel.x` source is `accel_source`. Returns the root and the machine file.
fn fake_repo(name: &str, records: &[(&str, String)], accel_source: &str) -> (PathBuf, PathBuf) {
    let d = std::env::temp_dir().join(format!("nc-sim-explained-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let lane = d.join("lane/nc-sim-machine");
    let runs = d.join(RUNS);
    std::fs::create_dir_all(&lane).expect("lane dir");
    std::fs::create_dir_all(&runs).expect("runs dir");
    std::fs::write(lane.join("expected.toml"), EXPECTED).expect("expected");
    std::fs::write(lane.join("01-air.nc"), AIR).expect("air");
    for (file, text) in records {
        std::fs::write(runs.join(file), text).expect("record");
    }
    let mill = mill_text().replacen(
        "[motion.accel.x]\nvalue = 10.0\nbasis = \"calibration\"\nsource = \"test value\"",
        &format!(
            "[motion.accel.x]\nvalue = 10.0\nbasis = \"calibration\"\nsource = \"{accel_source}\""
        ),
        1,
    );
    let machine = d.join("test-mill.toml");
    std::fs::write(&machine, mill).expect("machine");
    (d, machine)
}

fn estimate() -> f64 {
    let (rules, machine) =
        mill(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/motion-test-mill.toml"));
    cycle_time(&simulate(AIR, &rules, &machine), &machine)
        .seconds
        .expect("the test mill gives an estimate")
}

fn mill(path: &Path) -> (Rules, Machine) {
    load(path, &facts()).expect("the machine loads")
}

fn check(repo: &Path, rules: &Rules, machine: &Machine) -> Result<cycle_runs::RunChecks, String> {
    let lane = cycle_runs::lane_programs(EXPECTED).expect("lane");
    cycle_runs::check(repo, &repo.join(RUNS), &lane, rules, machine)
}

#[test]
fn a_run_outside_the_band_with_an_explanation_is_explained_not_failed() {
    let sim = estimate();
    let why = "the stopwatch ran on through the tool prompt";
    let (repo, path) = fake_repo(
        "explained",
        &[("a.toml", record(sim * 1.25, why, false))],
        "test value",
    );
    let (rules, machine) = mill(&path);
    let checks = check(&repo, &rules, &machine).expect("check");
    assert_eq!(
        (checks.compared(), checks.failed(), checks.explained()),
        (1, 0, 1)
    );
    let Verdict::Explained {
        explanation,
        why: band,
        ..
    } = &checks.checks[0].verdict
    else {
        panic!("{:?}", checks.checks);
    };
    assert_eq!(explanation, why);
    assert!(band.contains("outside the ±10% band"), "{band}");
    let md = cycle_runs::markdown(&checks, &machine.name);
    assert!(md.contains(&format!("explained (-20.0%): {why}")), "{md}");
    assert!(
        md.contains("- outside the band but explained in the record: 1"),
        "{md}"
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn an_explanation_on_a_run_inside_the_band_fails_as_stale() {
    let sim = estimate();
    let (repo, path) = fake_repo(
        "stale",
        &[("a.toml", record(sim, "old reason", false))],
        "test value",
    );
    let (rules, machine) = mill(&path);
    let checks = check(&repo, &rules, &machine).expect("check");
    let Verdict::Fails { why, .. } = &checks.checks[0].verdict else {
        panic!("{:?}", checks.checks);
    };
    assert!(why.contains("not there"), "{why}");
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn an_explanation_never_excuses_a_missing_estimate() {
    let (repo, _) = fake_repo(
        "no-estimate",
        &[("a.toml", record(10.0, "any reason", false))],
        "test value",
    );
    let (rules, machine) = common::rules_and_machine();
    let checks = check(&repo, &rules, &machine).expect("check");
    let Verdict::Fails { sim, why, .. } = &checks.checks[0].verdict else {
        panic!("{:?}", checks.checks);
    };
    assert_eq!(*sim, None);
    assert!(
        why.contains("no cycle time") && why.contains("motion.accel.x"),
        "{why}"
    );
    assert_eq!(checks.explained(), 0);
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn a_cycle_time_difference_needs_a_cycle_time() {
    let text = "date = \"2026-12-10\"\npathpilot_version = \"t\"\nprogram = \"lane/nc-sim-machine/05-g0-no-axis.nc\"\n\
                result = \"refused\"\nalarm_text = \"a\"\ncycle_time_difference = \"x\"\n";
    let e = RunRecord::from_toml(text).expect_err("no time to explain");
    assert!(
        e.contains("cycle_time_difference without cycle_time_s"),
        "{e}"
    );
}

#[test]
fn a_calibration_value_from_a_real_timed_run_is_listed_with_its_record() {
    let sim = estimate();
    let cited = format!("{RUNS}/a.toml");
    let (repo, path) = fake_repo(
        "cited",
        &[("a.toml", record(sim, "", false))],
        &format!("fitted to the X move of {cited}, 2026-12-10"),
    );
    let (rules, machine) = mill(&path);
    let checks = check(&repo, &rules, &machine).expect("check");
    assert_eq!(
        checks.citations,
        vec![Citation {
            param: "motion.accel.x".to_string(),
            record: cited.clone(),
        }]
    );
    let md = cycle_runs::markdown(&checks, &machine.name);
    assert!(
        md.contains(&format!("`motion.accel.x` from `{cited}`")),
        "{md}"
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn a_cited_run_that_is_missing_a_sample_or_not_a_record_is_an_error() {
    let sim = estimate();
    let cases = [
        ("missing", format!("{RUNS}/none.toml"), "does not exist"),
        ("sample", format!("{RUNS}/s.toml"), "is a sample"),
        ("folder", format!("{RUNS}/"), "not a run record file"),
        ("up", format!("{RUNS}/../x.toml"), "not a run record file"),
    ];
    for (name, source, want) in cases {
        let (repo, path) = fake_repo(name, &[("s.toml", record(sim, "", true))], &source);
        let (rules, machine) = mill(&path);
        let e = check(&repo, &rules, &machine).expect_err(name);
        assert!(
            e.starts_with("motion.accel.x: source names") && e.contains(want),
            "{name}: {e}"
        );
        let _ = std::fs::remove_dir_all(&repo);
    }
}

// The run sheet's first run is at 25 percent (CamCraftLabs#173). Its time must not be
// compared with the estimate at the programmed speeds, nor fitted into the machine file.
#[test]
fn a_run_timed_at_another_override_is_never_compared_explained_or_cited() {
    let sim = estimate();
    let cases = [
        ("feed", "feed_override_percent = 100", "25"),
        ("maxvel", "maxvel_override_percent = 100", "25"),
        ("no-feed", "feed_override_percent = 100", ""),
        ("no-maxvel", "maxvel_override_percent = 100", ""),
    ];
    for (name, line, percent) in cases {
        let key = line.trim_end_matches(" = 100");
        let new = if percent.is_empty() {
            String::new()
        } else {
            format!("{key} = {percent}")
        };
        for note in ["", "any reason"] {
            let text = record(sim, note, false).replace(line, &new);
            let (repo, path) = fake_repo(name, &[("a.toml", text)], "test value");
            let (rules, machine) = mill(&path);
            let checks = check(&repo, &rules, &machine).expect("check");
            let Verdict::Fails { why, .. } = &checks.checks[0].verdict else {
                panic!("{name}: {:?}", checks.checks);
            };
            assert!(why.contains(key) && why.contains("at 100"), "{name}: {why}");
            let _ = std::fs::remove_dir_all(&repo);
        }
        let text = record(sim, "", false).replace(line, &new);
        let source = format!("{RUNS}/a.toml");
        let (repo, path) = fake_repo(name, &[("a.toml", text)], &source);
        let (rules, machine) = mill(&path);
        let e = check(&repo, &rules, &machine).expect_err(name);
        assert!(
            e.contains("cannot calibrate") && e.contains(key),
            "{name}: {e}"
        );
        let _ = std::fs::remove_dir_all(&repo);
    }
}

#[test]
fn a_calibration_value_cannot_cite_another_machines_run() {
    let sim = estimate();
    let other = "data/machine-runs/other-mill";
    let (repo, path) = fake_repo(
        "other",
        &[("a.toml", record(sim, "", false))],
        &format!("fitted to {other}/b.toml"),
    );
    std::fs::create_dir_all(repo.join(other)).expect("other dir");
    std::fs::write(repo.join(other).join("b.toml"), record(sim, "", false)).expect("b");
    let (rules, machine) = mill(&path);
    let e = check(&repo, &rules, &machine).expect_err("another machine's run");
    assert!(
        e.starts_with("motion.accel.x: source names `data/machine-runs/other-mill/b.toml`")
            && e.contains("not a run of this machine"),
        "{e}"
    );
    // The command stops on it too; the machine's own run, given by a relative
    // --records folder, still passes.
    let cli = |source: &str| {
        let text = std::fs::read_to_string(&path).expect("machine").replacen(
            &format!("fitted to {other}/b.toml"),
            source,
            1,
        );
        let m = repo.join("cli-mill.toml");
        std::fs::write(&m, text).expect("cli machine");
        Command::new(env!("CARGO_BIN_EXE_nc-sim"))
            .current_dir(&repo)
            .args(["runs", "--machine"])
            .arg(&m)
            .args(["--records", RUNS, "--facts"])
            .arg(facts())
            .output()
            .expect("run nc-sim runs")
    };
    let out = cli(&format!("fitted to {other}/b.toml"));
    let err = String::from_utf8_lossy(&out.stderr);
    assert_ne!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("not a run of this machine"), "{err}");
    let out = cli(&format!("fitted to {RUNS}/a.toml"));
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        text.contains(&format!("`motion.accel.x` from `{RUNS}/a.toml`")),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn a_manual_value_cannot_cite_a_run() {
    let sim = estimate();
    let (repo, path) = fake_repo("manual", &[("a.toml", record(sim, "", false))], "x");
    let text = std::fs::read_to_string(&path).expect("machine").replacen(
        "[motion.rapid.x]\nvalue = 600.0\nbasis = \"calibration\"\nsource = \"test value\"",
        &format!("[motion.rapid.x]\nvalue = 600.0\nbasis = \"manual\"\npage = 1\nsource = \"{RUNS}/a.toml\""),
        1,
    );
    std::fs::write(&path, text).expect("machine");
    let (rules, machine) = mill(&path);
    let e = check(&repo, &rules, &machine).expect_err("manual");
    assert!(e.contains("only a calibration value"), "{e}");
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn every_run_the_770mx_machine_file_cites_is_a_real_timed_record() {
    let (_, machine) = common::rules_and_machine();
    let runs = root().join("data/machine-runs/tormach-770mx");
    let cited = cycle_runs::cited_runs(&root(), &runs, &machine).unwrap_or_else(|e| panic!("{e}"));
    for c in &cited {
        assert!(
            c.record.starts_with("data/machine-runs/tormach-770mx/"),
            "{c:?}"
        );
    }
}

#[test]
fn the_runs_command_exits_0_on_an_explained_run_and_1_on_a_bad_citation() {
    let sim = estimate();
    let (repo, path) = fake_repo(
        "cli",
        &[("a.toml", record(sim * 2.0, "known cause", false))],
        "test value",
    );
    let run = |machine: &Path| {
        Command::new(env!("CARGO_BIN_EXE_nc-sim"))
            .current_dir(&repo)
            .arg("runs")
            .arg("--machine")
            .arg(machine)
            .args(["--records", RUNS, "--facts"])
            .arg(facts())
            .output()
            .expect("run nc-sim runs")
    };
    let out = run(&path);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("explained (-50.0%): known cause"), "{text}");

    let bad = repo.join("bad-mill.toml");
    let mill = std::fs::read_to_string(&path).expect("machine").replacen(
        "source = \"test value\"",
        &format!("source = \"{RUNS}/none.toml\""),
        1,
    );
    std::fs::write(&bad, mill).expect("bad machine");
    let out = run(&bad);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_ne!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("does not exist"), "{err}");
    let _ = std::fs::remove_dir_all(&repo);
}
