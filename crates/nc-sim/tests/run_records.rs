//! The run record format and its comparison with the simulator (CamCraftLabs#99, #172).

mod common;

use std::path::PathBuf;

use nc_sim::run_record::{Comparison, RunRecord};
use nc_sim::simulate;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const GOOD: &str = "date = \"2026-12-10\"\npathpilot_version = \"x\"\n\
    program = \"lane/nc-sim-machine/02-x-travel.nc\"\nresult = \"accepted\"\n\
    cycle_time_s = 12.5\ncycle_time_source = \"control\"\n";

fn with(from: &str, to: &str) -> String {
    assert!(GOOD.contains(from), "{from}");
    GOOD.replace(from, to)
}

fn rejects(text: &str, words: &str) {
    match RunRecord::from_toml(text) {
        Ok(_) => panic!("accepted a bad record: {text}"),
        Err(e) => assert!(e.contains(words), "`{e}` lacks `{words}`"),
    }
}

#[test]
fn a_good_record_reads() {
    let r = RunRecord::from_toml(GOOD).expect("good");
    assert_eq!(r.result, "accepted");
    assert!(!r.sample);
}

#[test]
fn bad_records_are_rejected_with_the_reason() {
    rejects(&with("2026-12-10", "10 Dec"), "YYYY-MM-DD");
    rejects(&with("2026-12-10", "2026-13-10"), "YYYY-MM-DD");
    rejects(&with("\"x\"", "\" \""), "pathpilot_version");
    rejects(&with("lane/nc-sim-machine/02", "lane/../02"), "program");
    rejects(&with("\"accepted\"", "\"ok\""), "accepted or refused");
    rejects(&with("\"accepted\"", "\"refused\""), "alarm_text");
    rejects(&format!("{GOOD}alarm_text = \"x\"\n"), "no alarm_text");
    rejects(&with("\"control\"", "\"clock\""), "control or stopwatch");
    rejects(&with("12.5", "0.0"), "above zero");
    rejects(
        &with("cycle_time_s = 12.5\ncycle_time_source = \"control\"\n", ""),
        "cycle_time_s",
    );
    rejects(&format!("{GOOD}colour = 1\n"), "colour");
}

#[test]
fn a_measurement_needs_its_instrument() {
    let m = "[[measurement]]\nname = \"depth\"\nvalue = 0.1\nunit = \"in\"\ninstrument = \"\"\n";
    rejects(&format!("{GOOD}{m}"), "instrument");
    let ok = m.replace("instrument = \"\"", "instrument = \"depth gauge\"");
    assert_eq!(
        RunRecord::from_toml(&format!("{GOOD}{ok}"))
            .expect("ok")
            .measurement
            .len(),
        1
    );
}

#[test]
fn a_refused_run_may_have_no_cycle_time() {
    let t = "date = \"2026-12-10\"\npathpilot_version = \"x\"\nprogram = \"lane/nc-sim-machine/05-g0-no-axis.nc\"\n\
        result = \"refused\"\nalarm_text = \"text\"\n";
    assert!(RunRecord::from_toml(t).is_ok());
}

fn sim_of(program: &str) -> nc_sim::Run {
    let (rules, machine) = common::rules_and_machine();
    let text = std::fs::read_to_string(root().join(program)).expect("program");
    simulate(&text, &rules, &machine)
}

#[test]
fn the_comparison_finds_agreement_and_difference() {
    let acc = RunRecord::from_toml(GOOD).expect("good");
    assert_eq!(acc.compare(&sim_of(&acc.program)), Comparison::Same);
    let mut other = acc.clone();
    other.program = "lane/nc-sim-machine/05-g0-no-axis.nc".to_string();
    match other.compare(&sim_of(&other.program)) {
        Comparison::Differs(t) => assert!(t.contains("NS-AXIS-MISSING"), "{t}"),
        c => panic!("{c:?}"),
    }
    let mut refused = other.clone();
    refused.result = "refused".to_string();
    assert_eq!(refused.compare(&sim_of(&refused.program)), Comparison::Same);
}

#[test]
fn each_record_on_file_matches_the_simulator_or_explains_the_difference() {
    let dir = root().join("data/machine-runs/tormach-770mx");
    let mut seen = Vec::new();
    for e in std::fs::read_dir(&dir).expect("record folder") {
        let path = e.expect("entry").path();
        if path.extension().is_none_or(|x| x != "toml") {
            continue;
        }
        let name = path.display().to_string();
        let text = std::fs::read_to_string(&path).expect("record");
        let r = RunRecord::from_toml(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        match r.compare(&sim_of(&r.program)) {
            Comparison::Same => assert!(
                r.difference.is_empty(),
                "{name}: a difference is stated but there is none"
            ),
            Comparison::Differs(t) => {
                assert!(
                    !r.difference.trim().is_empty(),
                    "{name}: {t}; `difference` must explain it"
                );
            }
            Comparison::NotSimulated => {}
        }
        seen.push((r.sample, r.difference.is_empty()));
    }
    assert!(
        seen.iter().any(|s| s.0 && s.1),
        "a sample record that agrees"
    );
    assert!(
        seen.iter().any(|s| s.0 && !s.1),
        "a sample record that differs and explains it"
    );
}

/// The ```toml blocks of the run sheet: one blank record for each program.
fn blank_records() -> Vec<String> {
    let sheet = std::fs::read_to_string(root().join("lane/nc-sim-machine/RUN-SHEET.md"))
        .expect("run sheet");
    sheet
        .split("```toml\n")
        .skip(1)
        .map(|b| b.split("```").next().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn the_run_sheet_has_one_blank_record_for_each_program_and_each_fills_into_a_valid_record() {
    let mut programs: Vec<String> = std::fs::read_dir(root().join("lane/nc-sim-machine"))
        .expect("folder")
        .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".nc"))
        .collect();
    programs.sort();
    let blanks = blank_records();
    let mut named: Vec<String> = Vec::new();
    for b in &blanks {
        let blank = RunRecord::parse(b).expect("a blank record parses");
        assert!(
            blank.validate().is_err(),
            "a blank record is not valid: {b}"
        );
        named.push(
            blank
                .program
                .trim_start_matches("lane/nc-sim-machine/")
                .to_string(),
        );
        let mut filled = b
            .replace("date = \"\"", "date = \"2026-12-10\"")
            .replace("pathpilot_version = \"\"", "pathpilot_version = \"x\"")
            .replace("result = \"\"", "result = \"accepted\"")
            .replace("# cycle_time_s", "cycle_time_s")
            .replace("# cycle_time_source", "cycle_time_source")
            .replace("instrument = \"\"", "instrument = \"calipers\"");
        filled = filled.replace("cycle_time_s = 0.0", "cycle_time_s = 5.0");
        let r = RunRecord::from_toml(&filled).unwrap_or_else(|e| panic!("{e}: {filled}"));
        assert!(!r.sample);
    }
    named.sort();
    assert_eq!(named, programs, "one blank record for each program");
}
