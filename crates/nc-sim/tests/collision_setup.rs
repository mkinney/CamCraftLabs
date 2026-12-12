//! The collision check in machine coordinates with the values of the job
//! (CamCraftLabs#121): the table of the real 770MX file, the work offset and the tool
//! envelope, and "not simulated" wherever the machine position is not known.

mod common;

use std::path::PathBuf;
use std::process::{Command, Output};

use nc_sim::collision::{Collision, check_setup};
use nc_sim::{Outcome, Setup, report, simulate};

/// Program zero over the middle of the table, 5.75 in above it; a 1/4 in tool, 1.5 in long.
const OVER_TABLE: &str = "7,-3.75,-8";
const TOOL: &str = "0.25,1.5";
const START: &str = "G0 X0 Y0 Z1\n";

fn setup() -> Setup {
    Setup::from_args(Some(OVER_TABLE), Some(TOOL)).expect("setup")
}

fn check_with(body: &str, setup: &Setup) -> Collision {
    let (_, machine) = common::rules_and_machine();
    let run = common::run(body);
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.issues);
    check_setup(&run, &machine, setup)
}

/// The hits of `START` and `body`, as "line N: ...".
fn hits(body: &str) -> Vec<String> {
    check_with(&format!("{START}{body}"), &setup())
        .issues
        .into_iter()
        .map(|i| i.what)
        .collect()
}

fn reasons(body: &str) -> String {
    check_with(&format!("{START}{body}"), &setup())
        .not_simulated
        .join("\n")
}

#[test]
fn the_table_of_the_770mx_file_agrees_with_the_numbers_in_its_source() {
    let (_, m) = common::rules_and_machine();
    let t = m.geometry.table.as_ref().expect("table");
    // 26 x 8 in around X7 Y-3.75; top 13.75 in below the nose at Z0.
    assert_eq!([t.x_min, t.x_max], [7.0 - 13.0, 7.0 + 13.0]);
    assert_eq!([t.y_min, t.y_max], [-3.75 - 4.0, -3.75 + 4.0]);
    assert_eq!(t.z_max, -13.75);
    assert_eq!(t.z_min, t.z_max - m.travel.z);
    assert_eq!(t.basis.word(), "calibration", "derived, not printed");
    // The centre is the middle of the travel, which runs from X0 up and from Y0 down.
    assert_eq!([m.travel.x / 2.0, -m.travel.y / 2.0], [7.0, -3.75]);
}

#[test]
fn a_tool_into_the_table_is_reported_though_other_solids_are_missing() {
    let col = check_with(&format!("{START}G1 Z-5.8 F20"), &setup());
    assert!(!col.checked(), "column, head and enclosure are missing");
    assert_eq!(col.checked_against, ["table"]);
    assert_eq!(col.issues.len(), 1, "{:?}", col.issues);
    let i = &col.issues[0];
    assert_eq!(i.what, "line 7: the tool meets the table");
    let measured = i.measured.as_ref().expect("overlap");
    assert!(measured.0.contains("0.050 inch"), "{measured:?}");
    i.to_finding("a.nc").validate().expect("the shared form");
    let line = report::collision_line(&col);
    assert!(line.starts_with("1 collision finding(s)"), "{line}");
    assert!(line.contains("geometry.column"), "{line}");
}

#[test]
fn a_path_above_or_beside_the_table_has_no_hit() {
    assert!(hits("G1 Z-5.7 F20").is_empty());
    // X14 is machine X21, past the end of the table at X20.
    assert!(hits("G0 X14\nG1 Z-5.8 F20").is_empty());
    assert_eq!(hits("G0 X12\nG1 Z-5.8 F20").len(), 1);
}

#[test]
fn the_work_offset_decides() {
    let lower = Setup::from_args(Some("7,-3.75,-13"), Some(TOOL)).expect("setup");
    let body = format!("{START}G1 Z-1 F20");
    assert!(check_with(&body, &setup()).issues.is_empty());
    assert_eq!(check_with(&body, &lower).issues.len(), 1);
}

#[test]
fn metric_and_incremental_programs_are_placed_the_same_way() {
    assert_eq!(hits("G21\nG1 Z-147.32 F500").len(), 1);
    assert!(hits("G21\nG1 Z-144.78 F500").is_empty());
    assert_eq!(hits("G91\nG1 Z-6.8 F20").len(), 1);
}

#[test]
fn g53_and_g49_heights_are_those_of_the_spindle_nose() {
    // Nose at -12: the tip is at -13.5, above the table. At -12.5 it is in it.
    assert!(hits("G53 G1 Z-12 F20").is_empty());
    assert_eq!(hits("G53 G1 Z-12.5 F20").len(), 1);
    // Without G43 the program's Z is the nose: -8 - 4.3 - 1.5 = -13.8.
    assert!(hits("G1 Z-4.3 F20").is_empty());
    assert_eq!(hits("G49\nG1 Z-4.3 F20").len(), 1);
}

#[test]
fn a_canned_cycle_is_placed_only_when_its_start_is_in_the_same_coordinates() {
    assert_eq!(hits("G81 X1 Y1 Z-6 R0.5 F20").len(), 2, "down and up");
    let after_g53 = "G53 G0 Z0\nG81 X1 Y1 Z-6 R0.5 F20";
    assert!(hits(after_g53).is_empty());
    assert!(reasons(after_g53).contains("is not known"));
}

#[test]
fn a_second_work_offset_is_not_simulated_and_not_taken_for_the_first() {
    let body = "G55 G0 X1 Y1 Z-9";
    assert!(hits(body).is_empty());
    assert!(reasons(body).contains("a second work offset"));
    // Back in the first one the path is checked again.
    assert_eq!(hits("G55 G0 X1 Y1 Z1\nG54 G0 X0 Y0 Z1\nG1 Z-5.8").len(), 1);
}

#[test]
fn stored_positions_tool_changes_and_probing_lose_the_position() {
    // START alone already has one such move: the first one. G28 adds the move to the
    // stored position and the one away from it.
    for (body, more) in [
        ("G28\nG0 X1 Y1 Z1", 2),
        ("G91 G28 Z0\nG90 G0 Z1", 2),
        ("T2 M6\nG0 X1 Y1 Z1", 1),
        ("G38.2 Z0.5 F5\nG0 Z1", 1),
    ] {
        let why = reasons(body);
        assert!(why.contains(&format!("and {more} more")), "{body}: {why}");
        assert!(hits(body).is_empty(), "{body}");
    }
    // The end point is known again and still checked.
    assert_eq!(hits("G28\nG0 X1 Y1 Z-5.8").len(), 1);
}

#[test]
fn an_arc_between_different_coordinates_is_not_simulated() {
    let same = "G2 X2 Y0 I1 J0 F20";
    assert!(!reasons(same).contains("an arc"), "{}", reasons(same));
    let low = "G49\nG2 X2 Y0 Z-4.3 I1 J0 F20";
    assert!(reasons(low).contains("an arc starts and ends"));
    assert_eq!(hits(low).len(), 1, "the end point is known and checked");
    // With both ends above the table the arc cannot meet it.
    let high = "G49\nG2 X2 Y0 Z0.9 I1 J0 F20";
    assert!(!reasons(high).contains("an arc"), "{}", reasons(high));
}

#[test]
fn nothing_runs_without_the_work_offset_or_the_tool() {
    let body = format!("{START}G1 Z-9 F20");
    for (work, tool, needle) in [
        (None, Some(TOOL), "--work-offset"),
        (Some(OVER_TABLE), None, "--tool-envelope"),
    ] {
        let s = Setup::from_args(work, tool).expect("setup");
        let col = check_with(&body, &s);
        assert!(!col.checked() && col.checked_against.is_empty(), "{col:?}");
        assert!(col.issues.is_empty());
        assert!(
            col.not_simulated.iter().any(|r| r.contains(needle)),
            "{col:?}"
        );
    }
}

#[test]
fn one_envelope_for_two_tools_is_said() {
    assert!(reasons("T2 M6\nG43 H2 G0 X0 Y0 Z1").contains("2 tool changes"));
    assert!(!reasons("G1 X1 F20").contains("tool changes"));
}

#[test]
fn the_run_set_programs_stay_clear_of_the_table() {
    let (rules, machine) = common::rules_and_machine();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lane/nc-sim-machine");
    let mut seen = 0;
    for e in std::fs::read_dir(dir).expect("run set") {
        let path = e.expect("entry").path();
        if path.extension().is_none_or(|x| x != "nc") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("program");
        let run = simulate(&text, &rules, &machine);
        if run.outcome != Outcome::Accepted {
            continue;
        }
        let col = check_setup(&run, &machine, &setup());
        // Program 01 moves only Z, so X and Y are never known and no point can be checked.
        if path.ends_with("01-retract-spindle.nc") {
            assert!(col.checked_against.is_empty(), "{col:?}");
            continue;
        }
        assert_eq!(col.checked_against, ["table"], "{}", path.display());
        assert!(
            col.issues.is_empty(),
            "{}: {:?}",
            path.display(),
            col.issues
        );
        seen += 1;
    }
    assert!(seen >= 6, "{seen} accepted programs");
}

fn cli(name: &str, machine: &str, extra: &[&str]) -> Output {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let file = std::env::temp_dir().join(format!("nc-sim-setup-{}-{name}.nc", std::process::id()));
    std::fs::write(&file, format!("{}{START}G1 Z-5.8\nM30\n", common::HEAD)).expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_nc-sim"))
        .arg(&file)
        .arg("--machine")
        .arg(here.join(machine))
        .arg("--facts")
        .arg(here.join("../../data/ncfacts"))
        .args(extra)
        .output()
        .expect("run nc-sim");
    let _ = std::fs::remove_file(&file);
    out
}

const REAL: &str = "../../machines/tormach-770mx.toml";

#[test]
fn the_cli_takes_the_job_values() {
    let job = [
        "--work-offset",
        OVER_TABLE,
        "--tool-envelope",
        TOOL,
        "--start-position",
        "7,-3.75,0",
    ];
    let out = cli("brief", REAL, &job);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("the tool meets the table"), "{text}");

    let out = cli("json", REAL, &[&job[..], &["--format", "json"]].concat());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    let c = &v["collision"];
    assert_eq!(c["status"], "not_simulated");
    assert_eq!(c["frame"], "machine");
    assert_eq!(c["work_offset"], serde_json::json!([7.0, -3.75, -8.0]));
    assert_eq!(c["start_position"], serde_json::json!([7.0, -3.75, 0.0]));
    assert_eq!(c["checked_against"], serde_json::json!(["table"]));
    assert_eq!(c["tool"]["length"], 1.5);
    let findings = v["findings"]["findings"].as_array().expect("findings");
    assert!(findings.iter().any(|f| f["rule_id"] == "NS-COLLISION"));
}

#[test]
fn the_cli_refuses_job_values_that_it_cannot_use() {
    let program_frame = "tests/data/collision-test-mill.toml";
    for (name, machine, extra, needle) in [
        ("two", REAL, ["--work-offset", "1,2"], "--work-offset 1,2"),
        ("flat", REAL, ["--tool-envelope", "0,1"], "--tool-envelope"),
        (
            "frame",
            program_frame,
            ["--work-offset", OVER_TABLE],
            "geometry.frame",
        ),
        (
            "start",
            program_frame,
            ["--start-position", "7,-3.75,0"],
            "--start-position: the geometry",
        ),
    ] {
        let out = cli(name, machine, &extra);
        assert_eq!(out.status.code(), Some(2), "{name}");
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(err.contains(needle), "{err}");
    }
}
