//! The DRO reading of a travel program (02 to 04) against the simulated path
//! (CamCraftLabs#174): a machine that stops at another place than nc-sim says is open.

mod common;

use std::path::PathBuf;

use nc_sim::run_record::RunRecord;
use nc_sim::settle::{self, State};
use nc_sim::simulate;

/// Program, `checks` key and the far end that its header names, in inch.
const TRAVEL: [(&str, &str, f64); 3] = [
    ("02-x-travel.nc", "path.x_max", 3.0),
    ("03-y-travel.nc", "path.y_max", 2.5),
    ("04-z-travel.nc", "path.z_max", 3.0),
];

fn record(program: &str, extra: &str) -> String {
    format!(
        "date = \"2026-12-10\"\npathpilot_version = \"v\"\n\
         program = \"lane/nc-sim-machine/{program}\"\nresult = \"accepted\"\n\
         cycle_time_s = 10.0\ncycle_time_source = \"stopwatch\"\n{extra}"
    )
}

fn refused(program: &str, extra: &str) -> String {
    format!(
        "date = \"2026-12-10\"\npathpilot_version = \"v\"\n\
         program = \"lane/nc-sim-machine/{program}\"\nresult = \"refused\"\n\
         alarm_text = \"alarm\"\n{extra}"
    )
}

fn dro(key: &str, value: f64, unit: &str, resolution: f64) -> String {
    format!(
        "[[measurement]]\nname = \"DRO reading\"\nvalue = {value}\nunit = \"{unit}\"\n\
         instrument = \"control DRO\"\nresolution = {resolution}\nchecks = \"{key}\"\n"
    )
}

fn state_of(text: &str) -> State {
    let (rules, machine) = common::rules_and_machine();
    let r = RunRecord::from_toml(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = std::fs::read_to_string(root.join(&r.program)).expect("program");
    settle::check_record(&r, &simulate(&source, &rules, &machine), &machine)
}

#[test]
fn a_dro_reading_at_the_simulated_far_end_agrees_in_inch_and_mm() {
    for (program, key, far) in TRAVEL {
        for text in [
            dro(key, far, "in", 0.0001),
            dro(key, far + 0.0001, "in", 0.0001),
            dro(key, far * 25.4, "mm", 0.001),
        ] {
            assert_eq!(state_of(&record(program, &text)), State::Agrees, "{text}");
        }
    }
}

#[test]
fn a_dro_reading_off_the_simulated_far_end_is_open_until_explained() {
    for (program, key, far) in TRAVEL {
        let off = dro(key, far - 0.5, "in", 0.0001);
        match state_of(&record(program, &off)) {
            State::Open(t) => assert!(t.contains("simulated path") && t.contains(key), "{t}"),
            s => panic!("{program}: {s:?}"),
        }
        let why = format!("difference = \"document X p. 7\"\n{off}");
        assert!(matches!(
            state_of(&record(program, &why)),
            State::Explained(_)
        ));
    }
}

#[test]
fn an_accepted_travel_run_with_no_compared_reading_is_open() {
    for (program, key, _) in TRAVEL {
        match state_of(&record(program, "")) {
            State::Open(t) => assert!(t.contains(&format!("checks = \"{key}\"")), "{t}"),
            s => panic!("{program}: {s:?}"),
        }
    }
}

#[test]
fn a_run_the_machine_refused_needs_no_measurement_but_needs_its_explanation() {
    for program in ["02-x-travel.nc", "08-g73-peck-gap.nc"] {
        match state_of(&refused(program, "")) {
            State::Open(t) => assert!(t.contains("the machine refused the program"), "{t}"),
            s => panic!("{program}: {s:?}"),
        }
        assert!(matches!(
            state_of(&refused(program, "difference = \"document X p. 7\"\n")),
            State::Explained(_)
        ));
    }
}

#[test]
fn a_program_the_simulator_refuses_has_no_path_to_compare() {
    // nc-sim refuses 05, so it claims no far end: only the result differs.
    let text = record("05-g0-no-axis.nc", &dro("path.x_max", 99.0, "in", 0.0001));
    match state_of(&text) {
        State::Open(t) => assert!(
            t.contains("NS-AXIS-MISSING") && !t.contains("simulated path"),
            "{t}"
        ),
        s => panic!("{s:?}"),
    }
}
