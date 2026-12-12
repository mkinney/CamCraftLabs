//! The run record format and its comparison with the simulator (CamCraftLabs#99, #172).

mod common;

use std::path::PathBuf;

use nc_sim::run_record::{Comparison, RunRecord, serial_prefix_of};
use nc_sim::settle::{self, State};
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
    for key in ["feed_override_percent", "maxvel_override_percent"] {
        rejects(&format!("{GOOD}{key} = 0.0\n"), key);
        rejects(&format!("{GOOD}{key} = -25\n"), key);
    }
    rejects(&format!("{GOOD}colour = 1\n"), "colour");
}

#[test]
fn a_measurement_needs_its_instrument() {
    let m = "[[measurement]]\nname = \"depth\"\nvalue = 0.1\nunit = \"in\"\ninstrument = \"\"\n\
        resolution = 0.001\n";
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
    let (_, machine) = common::rules_and_machine();
    let mut seen = Vec::new();
    for e in std::fs::read_dir(&dir).expect("record folder") {
        let path = e.expect("entry").path();
        if path.extension().is_none_or(|x| x != "toml") {
            continue;
        }
        let name = path.display().to_string();
        let text = std::fs::read_to_string(&path).expect("record");
        let r = RunRecord::from_toml(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        // The accept/refuse result and the measurements that check the machine file
        // (`RunRecord::measurement_differences`), through `settle` (CamCraftLabs#174).
        let state = settle::check_record(&r, &sim_of(&r.program), &machine);
        if let State::Open(why) = state {
            panic!("{name}: {why}");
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
        // The blank carries the `checks` line that `settle` requires of an accepted run.
        if let Some(key) = settle::required_check(&blank.program) {
            assert!(
                blank
                    .measurement
                    .iter()
                    .any(|m| m.checks.as_deref() == Some(key)),
                "{} lacks `checks = \"{key}\"`",
                blank.program
            );
        }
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
            .replace("instrument = \"\"", "instrument = \"calipers\"")
            .replace("resolution = 0.0", "resolution = 0.001")
            .replace("serial_prefix = \"\"", "serial_prefix = \"MF\"");
        filled = filled
            .replace("cycle_time_s = 0.0", "cycle_time_s = 5.0")
            .replace("# feed_override_percent = 0", "feed_override_percent = 100")
            .replace(
                "# maxvel_override_percent = 0",
                "maxvel_override_percent = 100",
            );
        let r = RunRecord::from_toml(&filled).unwrap_or_else(|e| panic!("{e}: {filled}"));
        assert!(!r.sample);
        // Every blank asks for both overrides, so a filled one can be compared.
        assert_eq!(r.time_not_comparable(), None, "{filled}");
    }
    named.sort();
    assert_eq!(named, programs, "one blank record for each program");
}

const PECK: &str = "date = \"2026-12-10\"\npathpilot_version = \"x\"\n\
    program = \"lane/nc-sim-machine/08-g73-peck-gap.nc\"\nresult = \"accepted\"\n\
    cycle_time_s = 30.0\ncycle_time_source = \"stopwatch\"\n\
    [[measurement]]\nname = \"G73 peck gap\"\nvalue = VALUE\nunit = \"UNIT\"\n\
    instrument = \"control DRO\"\nresolution = RES\nchecks = \"cycles.peck_clearance\"\n";

fn peck(value: &str, unit: &str, res: &str) -> RunRecord {
    let t = PECK
        .replace("VALUE", value)
        .replace("UNIT", unit)
        .replace("RES", res);
    RunRecord::from_toml(&t).unwrap_or_else(|e| panic!("{e}: {t}"))
}

#[test]
fn a_measurement_needs_the_resolution_of_its_instrument() {
    let m =
        "[[measurement]]\nname = \"depth\"\nvalue = 0.1\nunit = \"in\"\ninstrument = \"gauge\"\n";
    rejects(&format!("{GOOD}{m}"), "resolution");
    rejects(&format!("{GOOD}{m}resolution = 0.0\n"), "resolution");
    rejects(&format!("{GOOD}{m}resolution = -0.001\n"), "resolution");
    assert!(RunRecord::from_toml(&format!("{GOOD}{m}resolution = 0.001\n")).is_ok());
}

#[test]
fn a_measurement_checks_only_a_known_machine_value_in_a_length_unit() {
    let t = PECK
        .replace("VALUE", "0.01")
        .replace("RES", "0.0001")
        .replace("UNIT", "in");
    rejects(
        &t.replace("cycles.peck_clearance", "travel.x"),
        "not one of",
    );
    rejects(&t.replace("\"in\"", "\"s\""), "in or mm");
}

#[test]
fn the_peck_gap_measurement_is_compared_with_the_machine_file() {
    let (_, machine) = common::rules_and_machine();
    let run = sim_of("lane/nc-sim-machine/08-g73-peck-gap.nc");
    assert_eq!(machine.cycles.peck_clearance, 0.01);
    // Equal, and one DRO count away: no difference.
    for v in ["0.0100", "0.0101", "0.0099"] {
        let d = peck(v, "in", "0.0001").measurement_differences(&machine, &run);
        assert!(d.is_empty(), "{v}: {d:?}");
    }
    // Two counts away: a difference that names the value and the key.
    let d = peck("0.0102", "in", "0.0001").measurement_differences(&machine, &run);
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0].contains("cycles.peck_clearance") && d[0].contains("0.0100"),
        "{d:?}"
    );
    // In mm: 0.254 mm is the same gap; 0.30 mm is not.
    let same = peck("0.254", "mm", "0.001").measurement_differences(&machine, &run);
    assert!(same.is_empty(), "{same:?}");
    let off = peck("0.30", "mm", "0.001").measurement_differences(&machine, &run);
    assert_eq!(off.len(), 1, "{off:?}");
    // A measurement that checks nothing is not compared.
    let mut free = peck("0.5", "in", "0.001");
    free.measurement[0].checks = None;
    assert!(free.measurement_differences(&machine, &run).is_empty());
}

#[test]
fn the_serial_prefix_is_mf_or_ml_and_the_records_agree_on_it() {
    rejects(&format!("{GOOD}serial_prefix = \"MX\"\n"), "MF or ML");
    let with = |p: &str, sample: bool| {
        let mut r = RunRecord::from_toml(&format!("{GOOD}serial_prefix = \"{p}\"\n")).expect("ok");
        r.sample = sample;
        r
    };
    let plain = RunRecord::from_toml(GOOD).expect("good");
    assert_eq!(serial_prefix_of(std::slice::from_ref(&plain)), Ok(None));
    assert_eq!(
        serial_prefix_of(&[plain, with("ML", false), with("ML", false)]),
        Ok(Some("ML".to_string()))
    );
    // A sample says nothing about the shop's machine.
    assert_eq!(
        serial_prefix_of(&[with("MF", true), with("ML", false)]),
        Ok(Some("ML".to_string()))
    );
    let two = serial_prefix_of(&[with("MF", false), with("ML", false)]);
    assert!(two.is_err_and(|e| e.contains("two serial prefixes")));
}

#[test]
fn the_machine_file_follows_the_serial_prefix_that_the_runs_name() {
    let (_, machine) = common::rules_and_machine();
    let prefix = common::file_prefix(&common::real_records(), &machine).expect("one prefix");
    assert_eq!(
        common::file_column(&machine),
        common::prefix_column(prefix.as_deref()),
        "machines/tormach-770mx.toml [spindle] min_rpm, [feed] max_per_min, x, y, z must be \
         the {} column of docs/nc-sim-770mx-manual-values.md, with their [sources]",
        prefix.as_deref().unwrap_or("stricter-of-two")
    );
    // A named prefix moves at least one value, so records that name it cannot pass while
    // the file stays at another column.
    for p in ["MF", "ML"] {
        assert_ne!(
            common::prefix_column(Some(p)),
            common::prefix_column(None),
            "{p}"
        );
    }
}

#[test]
fn a_run_that_names_another_prefix_than_the_machine_file_fails() {
    let (_, machine) = common::rules_and_machine();
    // The owner's answer is in the file (CamCraftLabs#173, 2026-12-11); a record that
    // names the other manual contradicts it and must fail.
    assert_eq!(machine.serial_prefix.as_deref(), Some("MF"));
    let ml = RunRecord::from_toml(&format!("{GOOD}serial_prefix = \"ML\"\n")).expect("ok");
    let err = common::file_prefix(std::slice::from_ref(&ml), &machine)
        .expect_err("an ML record against an MF file");
    assert!(err.contains("MF") && err.contains("ML"), "{err}");
}
