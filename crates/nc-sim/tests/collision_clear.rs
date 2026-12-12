//! When the collision check in machine coordinates may say "checked: no collision"
//! (CamCraftLabs#121): all four solids are there, the job gives the work offset, the tool
//! and the start position, and nothing moves the machine to a place that no fact gives.

mod common;

use std::path::PathBuf;

use nc_sim::collision::{Collision, check_setup};
use nc_sim::{Machine, Outcome, Setup, report, simulate};

/// The spindle over the middle of the table, at the top of Z.
const START: &str = "7,-3.75,0";
/// A path with no tool change: the tool of the job is in the spindle.
const CLEAR: &str = "G53 G0 Z0\nG54 G0 X0 Y0\nG43 H1 G0 Z1\nG1 Z0.5\n";

/// The 770MX file with the column, head and enclosure of the carrier test mill: test
/// fixtures, not measurements of the machine.
fn whole_machine() -> Machine {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(here.join("tests/data/carrier-test-mill.toml"))
        .expect("the test machine");
    let boxes = Machine::from_toml(&text).expect("machine").geometry;
    let (_, mut m) = common::rules_and_machine();
    m.geometry.head = boxes.head;
    m.geometry.column = boxes.column;
    m.geometry.enclosure = boxes.enclosure;
    m
}

fn check(body: &str, start: Option<&str>) -> Collision {
    let (rules, _) = common::rules_and_machine();
    let machine = whole_machine();
    let text = format!("G20 G17 G90 G91.1 G94 G40 G49 G80\nS3000 M3\nF20\n{body}M30\n");
    let run = simulate(&text, &rules, &machine);
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.issues);
    let setup = Setup::from_args(Some("7,-3.75,-8"), Some("0.25,1.5,1.8,2"))
        .and_then(|s| s.with_start(start))
        .expect("setup");
    check_setup(&run, &machine, &setup)
}

#[test]
fn a_clear_path_from_a_known_start_is_checked() {
    let col = check(CLEAR, Some(START));
    assert!(col.checked(), "{:?}", col.not_simulated);
    assert!(col.issues.is_empty(), "{:?}", col.issues);
    assert_eq!(
        col.checked_against,
        ["table", "column", "head", "enclosure"]
    );
    assert_eq!(report::collision_line(&col), "checked: no collision");
}

#[test]
fn without_the_start_the_same_path_is_not_simulated() {
    let col = check(CLEAR, None);
    assert!(!col.checked());
    assert_eq!(col.not_simulated.len(), 1, "{:?}", col.not_simulated);
    assert!(col.not_simulated[0].contains("--start-position"));
}

#[test]
fn the_way_from_the_start_is_checked() {
    // The nose at Z-10.5 puts the tip at Z-14, inside the table. The program goes up
    // from there, so only the start itself is in the table.
    let body = "G53 G0 Z0\nG0 X0 Y0\n";
    let low = check(body, Some("7,-3.75,-10.5"));
    assert!(low.issues.iter().any(|i| i.what.contains("the table")));
    let high = check(body, Some(START));
    assert!(high.checked(), "{:?}", high.not_simulated);
    assert!(high.issues.is_empty(), "{:?}", high.issues);
}

#[test]
fn an_incremental_move_counts_from_the_start_in_both_units() {
    // The tip is 3.5 in below the nose; the table top is at Z-13.75.
    for (units, down, hits) in [
        ("G20", "-10", 0),
        ("G20", "-10.5", 1),
        ("G21", "-254", 0),
        ("G21", "-266.7", 1),
    ] {
        let col = check(&format!("{units}\nG91 G0 Z{down}\n"), Some(START));
        assert!(col.checked(), "{:?}", col.not_simulated);
        assert_eq!(col.issues.len(), hits, "{units} {down}: {:?}", col.issues);
    }
}

#[test]
fn a_lost_position_is_never_clear_though_the_start_is_known() {
    for (body, why) in [
        // The change comes last: every move is placed, but the motion of M6 is not known.
        ("T2 M6\n", "M6 moves the machine"),
        ("G28\n", "G28/G30"),
        ("G38.2 Z0.5 F5\nG0 Z1\n", "a probing move"),
        ("G55 G0 X1\n", "a second work offset"),
    ] {
        let col = check(&format!("{CLEAR}{body}"), Some(START));
        assert!(!col.checked(), "{body}");
        let reasons = col.not_simulated.join("\n");
        assert!(reasons.contains(why), "{body}: {reasons}");
        assert!(!reasons.contains("--start-position"), "{body}: {reasons}");
    }
}

#[test]
fn a_tool_used_before_the_one_change_is_named() {
    let named = |body: &str| {
        let reasons = check(body, Some(START)).not_simulated.join("\n");
        reasons.contains("the tool before the change is not known")
    };
    assert!(named(&format!("{CLEAR}T2 M6\nG43 H2 G0 X0 Y0 Z1\n")));
    assert!(!named(&format!("T1 M6\n{CLEAR}")));
}

#[test]
fn nothing_is_claimed_when_no_point_was_checked() {
    // Z has no known place, so neither the way nor the end point can be checked.
    let col = check("G0 X0 Y0\n", None);
    assert!(col.checked_against.is_empty(), "{col:?}");
    let line = report::collision_line(&col);
    assert!(line.starts_with("not simulated"), "{line}");
}
