//! Settling the 770MX runs against nc-sim (CamCraftLabs#174): a difference needs a cited
//! page, the measured peck gap is compared with the machine file, and the set is settled
//! only when every program has a real record that agrees or is explained.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use nc_sim::run_record::{RunRecord, cites_a_page};
use nc_sim::settle::{self, State};
use nc_sim::simulate;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn set() -> PathBuf {
    root().join("lane/nc-sim-machine")
}

/// A real record of `program` (file name in the set) with the given result.
fn record(program: &str, result: &str, extra: &str) -> String {
    let head = format!(
        "date = \"2026-12-10\"\npathpilot_version = \"v\"\nprogram = \"lane/nc-sim-machine/{program}\"\nresult = \"{result}\"\n"
    );
    let tail = if result == "refused" {
        "alarm_text = \"alarm\"\n"
    } else {
        "cycle_time_s = 10.0\ncycle_time_source = \"stopwatch\"\n"
    };
    format!("{head}{tail}{extra}")
}

/// A measurement that checks nothing in the machine file (a part size).
fn part(name: &str, value: f64, unit: &str, resolution: f64) -> String {
    format!(
        "[[measurement]]\nname = \"{name}\"\nvalue = {value}\nunit = \"{unit}\"\ninstrument = \"control DRO\"\nresolution = {resolution}\n"
    )
}

/// A peck-gap measurement: it checks `cycles.peck_clearance`
/// (decisions/99-run-record-prefix-and-gap.md).
fn gap(name: &str, value: f64, unit: &str, resolution: f64) -> String {
    format!(
        "{}checks = \"cycles.peck_clearance\"\n",
        part(name, value, unit, resolution)
    )
}

fn state_of(text: &str) -> State {
    let (rules, machine) = common::rules_and_machine();
    let r = RunRecord::from_toml(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let source = std::fs::read_to_string(root().join(&r.program)).expect("program");
    settle::check_record(&r, &simulate(&source, &rules, &machine), &machine)
}

#[test]
fn a_page_citation_is_recognised() {
    for yes in [
        "UM10587 0626A p. 223",
        "p.12",
        "manual pp. 60 to 67",
        "TD10627 (p. 2)",
        "appendix p. A-4",
    ] {
        assert!(cites_a_page(yes), "{yes}");
    }
    for no in [
        "",
        "the control does it",
        "rs274 2.9.4",
        "see step. 4",
        "app. 5",
        "p. none",
    ] {
        assert!(!cites_a_page(no), "{no}");
    }
}

#[test]
fn a_real_difference_must_cite_a_page_and_a_sample_need_not() {
    let uncited = record(
        "05-g0-no-axis.nc",
        "accepted",
        "difference = \"it runs on\"\n",
    );
    let e = RunRecord::from_toml(&uncited).expect_err("uncited");
    assert!(e.contains("cites no fact") && e.contains("p. N"), "{e}");
    let cited = uncited.replace(
        "it runs on",
        "UM10587 0626A p. 999 says G0 alone is allowed",
    );
    assert!(RunRecord::from_toml(&cited).is_ok());
    assert!(RunRecord::from_toml(&format!("sample = true\n{uncited}")).is_ok());
}

#[test]
fn a_measurement_needs_a_resolution_above_zero() {
    let base = record("08-g73-peck-gap.nc", "accepted", "");
    for bad in [0.0, -0.001] {
        let e = RunRecord::from_toml(&format!("{base}{}", gap("G73 peck gap", 0.01, "in", bad)))
            .expect_err("bad resolution");
        assert!(e.contains("resolution"), "{e}");
    }
    let missing = format!(
        "{base}[[measurement]]\nname = \"x\"\nvalue = 1.0\nunit = \"in\"\ninstrument = \"calipers\"\n"
    );
    let e = RunRecord::from_toml(&missing).expect_err("no resolution");
    assert!(e.contains("resolution"), "{e}");
}

#[test]
fn a_peck_gap_that_matches_the_machine_file_agrees() {
    let inch = record(
        "08-g73-peck-gap.nc",
        "accepted",
        &gap("G73 peck gap", 0.0105, "in", 0.001),
    );
    assert_eq!(state_of(&inch), State::Agrees);
    // 0.010 in is 0.254 mm; the same gap read in mm agrees too.
    let mm = record(
        "09-g83-peck-gap.nc",
        "accepted",
        &gap("G83 re-entry gap", 0.25, "mm", 0.01),
    );
    assert_eq!(state_of(&mm), State::Agrees);
}

#[test]
fn a_peck_gap_off_by_more_than_the_resolution_is_open_until_explained() {
    let off = record(
        "08-g73-peck-gap.nc",
        "accepted",
        &gap("G73 peck gap", 0.02, "in", 0.0001),
    );
    match state_of(&off) {
        State::Open(t) => assert!(
            t.contains("G73 peck gap") && t.contains("0.0100") && t.contains("page"),
            "{t}"
        ),
        s => panic!("{s:?}"),
    }
    let explained = record(
        "08-g73-peck-gap.nc",
        "accepted",
        &format!(
            "difference = \"a cited fact, document X p. 7\"\n{}",
            gap("G73 peck gap", 0.02, "in", 0.0001)
        ),
    );
    match state_of(&explained) {
        State::Explained(t) => assert!(t.contains("measured 0.02 in"), "{t}"),
        s => panic!("{s:?}"),
    }
    let thou = record(
        "09-g83-peck-gap.nc",
        "accepted",
        &gap("G83 re-entry gap", 10.0, "thou", 1.0),
    );
    let e = RunRecord::from_toml(&thou).expect_err("a gap in thou");
    assert!(e.contains("in or mm"), "{e}");
}

#[test]
fn a_peck_gap_one_step_off_agrees_in_both_directions_and_two_steps_do_not() {
    // The machine file gives 0.010 in; the DRO reads 0.001 in.
    for agrees in [0.011, 0.009] {
        let r = record(
            "08-g73-peck-gap.nc",
            "accepted",
            &gap("G73 peck gap", agrees, "in", 0.001),
        );
        assert_eq!(state_of(&r), State::Agrees, "{agrees}");
    }
    for off in [0.012, 0.008] {
        let r = record(
            "09-g83-peck-gap.nc",
            "accepted",
            &gap("G83 re-entry gap", off, "in", 0.001),
        );
        assert!(matches!(state_of(&r), State::Open(_)), "{off}");
    }
}

#[test]
fn a_peck_program_with_no_gap_measurement_is_open() {
    let cases = [
        ("08-g73-peck-gap.nc", String::new()),
        // The gap is written down but checks nothing, so it is not compared.
        (
            "09-g83-peck-gap.nc",
            part("G83 re-entry gap", 0.010, "in", 0.001),
        ),
        (
            "08-g73-peck-gap.nc",
            "difference = \"document X p. 7\"\n".to_string(),
        ),
    ];
    for (program, extra) in cases {
        match state_of(&record(program, "accepted", &extra)) {
            State::Open(t) => assert!(
                t.contains("no measurement with `checks = \"cycles.peck_clearance\"`"),
                "{t}"
            ),
            s => panic!("{program}: {s:?}"),
        }
    }
    let (rules, machine) = common::rules_and_machine();
    let dir = scratch("settle-no-gap");
    write_agreeing_records(&dir);
    std::fs::write(
        dir.join("2026-12-10-08-g73-peck-gap.nc.toml"),
        record("08-g73-peck-gap.nc", "accepted", ""),
    )
    .expect("write");
    let s = settle::settle(&root(), &dir, &set(), &rules, &machine).expect("settle");
    assert_eq!(s.open(), 1);
    assert!(!s.settled());
}

#[test]
fn the_gap_is_found_by_its_checks_key_not_by_its_name() {
    // Any name: the `checks` key makes it the peck gap (main's record convention).
    let ok = record(
        "08-g73-peck-gap.nc",
        "accepted",
        &gap("Z rise after a peck", 0.010, "in", 0.001),
    );
    assert_eq!(state_of(&ok), State::Agrees);
    let off = ok.replace("value = 0.01\n", "value = 0.02\n");
    assert_ne!(off, ok);
    match state_of(&off) {
        State::Open(t) => assert!(t.contains("Z rise after a peck"), "{t}"),
        s => panic!("{s:?}"),
    }
}

#[test]
fn a_part_measurement_is_not_compared() {
    let pocket = record(
        "10-part-a-square-pocket.nc",
        "accepted",
        &part("pocket X (nominal 0.900)", 0.95, "in", 0.001),
    );
    assert_eq!(state_of(&pocket), State::Agrees);
}

#[test]
fn a_result_that_differs_is_open_until_explained_and_a_stated_difference_needs_one() {
    match state_of(&record("05-g0-no-axis.nc", "accepted", "")) {
        State::Open(t) => assert!(t.contains("NS-AXIS-MISSING"), "{t}"),
        s => panic!("{s:?}"),
    }
    let explained = record(
        "05-g0-no-axis.nc",
        "accepted",
        "difference = \"document Y p. 12 says so\"\n",
    );
    assert!(matches!(state_of(&explained), State::Explained(_)));
    let stated = record(
        "01-retract-spindle.nc",
        "accepted",
        "difference = \"document Y p. 12\"\n",
    );
    assert!(matches!(state_of(&stated), State::Open(t) if t.contains("there is none")));
}

/// A fresh, empty folder under the target directory for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

/// A folder with only the sample records on file, so a test of them still holds when the
/// owner's real records are there too.
fn samples_only(name: &str) -> PathBuf {
    let dir = scratch(name);
    for e in std::fs::read_dir(root().join("data/machine-runs/tormach-770mx")).expect("folder") {
        let path = e.expect("entry").path();
        let file = path.file_name().expect("name").to_string_lossy();
        if file.starts_with("sample-") {
            std::fs::copy(&path, dir.join(&*file)).expect("copy");
        }
    }
    dir
}

/// One agreeing real record for each program of the set, as `expected.toml` says.
fn write_agreeing_records(dir: &Path) {
    let expected: toml::Value =
        toml::from_str(&std::fs::read_to_string(set().join("expected.toml")).expect("expected"))
            .expect("toml");
    for p in expected["program"].as_array().expect("programs") {
        let file = p["file"].as_str().expect("file");
        let result = p["result"].as_str().expect("result");
        let dro = |axis: &str, v: f64| {
            let m = part("DRO at the far end", v, "in", 0.0001);
            format!("{m}checks = \"path.{axis}_max\"\n")
        };
        let extra = match file {
            f if f.starts_with("02") => dro("x", 3.0),
            f if f.starts_with("03") => dro("y", 2.5),
            f if f.starts_with("04") => dro("z", 3.0),
            f if f.starts_with("08") => gap("G73 peck gap", 0.010, "in", 0.0001),
            f if f.starts_with("09") => gap("G83 re-entry gap", 0.010, "in", 0.0001),
            _ => String::new(),
        };
        std::fs::write(
            dir.join(format!("2026-12-10-{file}.toml")),
            record(file, result, &extra),
        )
        .expect("write");
    }
}

#[test]
fn the_set_settles_only_when_every_program_has_a_real_record_that_agrees() {
    let (rules, machine) = common::rules_and_machine();
    let dir = scratch("settle-all");
    write_agreeing_records(&dir);
    let s = settle::settle(&root(), &dir, &set(), &rules, &machine).expect("settle");
    assert_eq!(s.checks.len(), 11);
    assert!(s.missing.is_empty(), "{:?}", s.missing);
    assert!(s.settled(), "{}", settle::markdown(&s, &machine.name));

    std::fs::remove_file(dir.join("2026-12-10-07-g54-1-p501.nc.toml")).expect("remove");
    let s = settle::settle(&root(), &dir, &set(), &rules, &machine).expect("settle");
    assert_eq!(s.missing, vec!["07-g54-1-p501.nc".to_string()]);
    assert!(!s.settled());

    let off = record(
        "08-g73-peck-gap.nc",
        "accepted",
        &gap("G73 peck gap", 0.03, "in", 0.0001),
    );
    std::fs::write(
        dir.join("2026-12-10-07-g54-1-p501.nc.toml"),
        record("07-g54-1-p501.nc", "refused", ""),
    )
    .expect("write");
    std::fs::write(dir.join("2026-12-11-08-again.toml"), off).expect("write");
    let s = settle::settle(&root(), &dir, &set(), &rules, &machine).expect("settle");
    assert_eq!(s.open(), 1);
    assert!(!s.settled());
    assert!(settle::markdown(&s, "m").contains("**open**: `G73 peck gap`"));
}

#[test]
fn sample_records_alone_settle_nothing() {
    let (rules, machine) = common::rules_and_machine();
    let dir = samples_only("settle-samples");
    let s = settle::settle(&root(), &dir, &set(), &rules, &machine).expect("settle");
    assert_eq!(s.checks.len(), 2);
    assert!(s.checks.iter().all(|c| c.sample));
    assert_eq!(s.missing.len(), 11);
    assert_eq!(s.open(), 0);
    assert!(!s.settled());
    let md = settle::markdown(&s, &machine.name);
    assert!(
        md.contains("real records: 0") && md.contains("**not settled**"),
        "{md}"
    );
}

#[test]
fn the_settle_command_exits_1_until_the_runs_settle_and_0_after() {
    let settle_in = |records: Option<&Path>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_nc-sim"));
        c.current_dir(root())
            .args(["settle", "--machine", "tormach-770mx"]);
        if let Some(dir) = records {
            c.arg("--records").arg(dir);
        }
        let out = c.output().expect("run");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        (out.status.code(), text)
    };
    let (code, out) = settle_in(Some(&samples_only("settle-cli-samples")));
    assert_eq!(code, Some(1), "{out}");
    let missing = "programs with no real record: 01-retract-spindle.nc";
    assert!(out.contains(missing), "{out}");

    let dir = scratch("settle-cli");
    write_agreeing_records(&dir);
    let (code, out) = settle_in(Some(&dir));
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("- settled:"), "{out}");

    // With no `--records` the command reads the records on file, whatever is there today.
    let (rules, machine) = common::rules_and_machine();
    let on_file = root().join("data/machine-runs/tormach-770mx");
    let s = settle::settle(&root(), &on_file, &set(), &rules, &machine).expect("settle");
    let (code, out) = settle_in(None);
    assert_eq!(code, Some(if s.settled() { 0 } else { 1 }), "{out}");
}
