//! Cycle time against the owner's timed air cuts (CamCraftLabs#178). The harness is
//! always run; until real records exist it says so and compares nothing.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use nc_sim::{Outcome, cycle_time, run_record::RunRecord, simulate};

/// First band for the comparison, stated in docs/decisions/121-nc-sim-cycle-runs.md.
const TOLERANCE: f64 = 0.10;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn air_cut_programs() -> BTreeSet<String> {
    let text = std::fs::read_to_string(root().join("lane/nc-sim-machine/expected.toml"))
        .expect("expected.toml");
    let value: toml::Value = toml::from_str(&text).expect("expected.toml parses");
    value["program"]
        .as_array()
        .expect("[[program]] tables")
        .iter()
        .filter(|p| p["air"].as_bool().expect("air"))
        .filter_map(|p| p["file"].as_str())
        .map(str::to_string)
        .collect()
}

/// The comparison itself, kept apart from the files so its edges are tested too.
fn cycle_difference(sim: Option<f64>, measured: Option<f64>, tolerance: f64) -> Option<String> {
    let Some(measured) = measured else {
        return Some("the air-cut record has no cycle_time_s to compare".to_string());
    };
    let Some(sim) = sim else {
        return Some("the simulator has no cycle time".to_string());
    };
    if !measured.is_finite() || measured <= 0.0 {
        return Some(format!(
            "the recorded cycle time {measured} is not above zero"
        ));
    }
    let relative = (sim - measured).abs() / measured;
    (relative > tolerance).then(|| {
        format!(
            "simulated {sim:.3} s against recorded {measured:.3} s differs by {:.1}%, outside the ±{:.0}% band",
            relative * 100.0,
            tolerance * 100.0
        )
    })
}

#[test]
fn the_comparison_catches_a_missing_estimate_and_a_run_outside_the_band() {
    assert_eq!(cycle_difference(Some(10.5), Some(10.0), TOLERANCE), None);
    assert!(cycle_difference(None, Some(10.0), TOLERANCE).is_some());
    assert!(cycle_difference(Some(11.2), Some(10.0), TOLERANCE).is_some());
    assert!(cycle_difference(Some(10.0), Some(0.0), TOLERANCE).is_some());
}

#[test]
fn a_real_air_cut_record_with_no_cycle_time_fails_instead_of_being_skipped() {
    let why = cycle_difference(Some(10.0), None, TOLERANCE).expect("a missing time is reported");
    assert!(why.contains("no cycle_time_s"), "{why}");
}

#[test]
fn each_real_air_cut_record_is_compared_within_the_stated_tolerance() {
    let air = air_cut_programs();
    let dir = root().join("data/machine-runs/tormach-770mx");
    let (rules, machine) = common::rules_and_machine();
    let mut compared = 0;
    for entry in std::fs::read_dir(&dir).expect("record folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|x| x != "toml") {
            continue;
        }
        let name = path.display().to_string();
        let text = std::fs::read_to_string(&path).expect("record");
        let record = RunRecord::from_toml(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        if record.sample {
            continue;
        }
        let program = Path::new(&record.program);
        let Some(file) = program.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        if !air.contains(&file) {
            continue;
        }
        let run = simulate(
            &std::fs::read_to_string(root().join(&record.program)).expect("program"),
            &rules,
            &machine,
        );
        if run.outcome != Outcome::Accepted {
            eprintln!(
                "{name}: the simulator does not accept the program; the run-record test owns that difference"
            );
            continue;
        }
        let estimate = cycle_time(&run, &machine);
        if let Some(why) = cycle_difference(estimate.seconds, record.cycle_time_s, TOLERANCE) {
            panic!(
                "{name}: {why}. Explain the run in its record or change a motion calibration value with this record as its source (CamCraftLabs#178)."
            );
        }
        compared += 1;
    }
    if compared == 0 {
        eprintln!(
            "no real air-cut records yet: CamCraftLabs#173 owns the owner's timed runs, so this harness compared nothing"
        );
    } else {
        println!(
            "compared {compared} real air-cut records within ±{:.0}%",
            TOLERANCE * 100.0
        );
    }
}
