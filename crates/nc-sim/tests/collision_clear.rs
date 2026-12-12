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
    check_tool(body, start, "0.25,1.5,1.8,2")
}

fn check_tool(body: &str, start: Option<&str>, tool: &str) -> Collision {
    let (rules, _) = common::rules_and_machine();
    let machine = whole_machine();
    let text = format!("G20 G17 G90 G91.1 G94 G40 G49 G80\nS3000 M3\nF20\n{body}M30\n");
    let run = simulate(&text, &rules, &machine);
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.issues);
    let setup = Setup::from_args(Some("7,-3.75,-8"), Some(tool))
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

/// The reason that names moves with cutter compensation, if there is one.
fn compensation(col: &Collision) -> Option<&String> {
    col.not_simulated.iter().find(|r| r.contains("G41/G42"))
}

#[test]
fn a_compensated_path_beside_the_table_is_never_clear() {
    // The table edge is at work Y4, its top at work Z-5.75. The 1 in tool runs past it at
    // Y4.6; G42 moves it 0.5 in to the right of the path, over the edge.
    let run = |on: &str, off: &str, y: &str| {
        let body = format!(
            "G53 G0 Z0\nG54 G0 X0 Y0\nG43 H1 G0 Z1\nG0 X-5 Y4.6\nG0 Z-6\n\
             {on}G1 X-4 Y{y}\nG1 X4\nG0 Z1\n{off}G0 X5\n"
        );
        check_tool(&body, Some(START), "1,3,1.8,2")
    };
    for on in ["G42 D1 ", "G41 D1 "] {
        let col = run(on, "G40 ", "4.6");
        assert!(!col.checked(), "{on}: {:?}", col.not_simulated);
        assert_eq!(col.not_simulated.len(), 1, "{:?}", col.not_simulated);
        let why = compensation(&col).expect("the reason");
        // The two cuts, the way up, and the way back to the path after G40.
        assert!(why.starts_with("line 9 and 3 more: "), "{why}");
        let line = report::collision_line(&col);
        assert!(
            line.contains("The whole check is not simulated: line 9"),
            "{line}"
        );
    }
    // Without compensation the same path is clear; with the offset by hand it hits.
    let col = run("", "", "4.6");
    assert_eq!(report::collision_line(&col), "checked: no collision");
    assert!(!run("", "", "4.1").issues.is_empty());
}

#[test]
fn after_g40_the_tool_is_beside_the_path_until_its_axes_are_given() {
    let count = |after: &str| {
        let body = format!("{CLEAR}G41 D1 G1 X1 Y1\nG40\n{after}");
        let col = check(&body, Some(START));
        let why = compensation(&col).expect("the reason").clone();
        match why.split_once(" more: ") {
            Some((n, _)) => n.rsplit(' ').next().and_then(|n| n.parse().ok()),
            None => Some(0),
        }
    };
    // How many moves are named after the first one (the G41 move).
    assert_eq!(count(""), Some(0));
    assert_eq!(count("G0 X0 Y0\nG0 X1\n"), Some(1));
    assert_eq!(count("G0 Z1\nG0 X0\nG0 Y0\nG0 X1\n"), Some(3));
    assert_eq!(count("G91 G0 X1 Y1\nG90 G0 X0 Y0\nG0 X1\n"), Some(2));
    // A cycle goes to its X and Y; its first move is the way up to R.
    assert_eq!(count("G81 X0 Y0 Z0.4 R0.6\nG0 X1\n"), Some(2));
    // G41 and G40 with no move between them never move the tool.
    let col = check(&format!("{CLEAR}G41 D1\nG40\nG0 X1\n"), Some(START));
    assert!(col.checked(), "{:?}", col.not_simulated);
}

#[test]
fn a_cycle_before_the_first_move_is_named_as_that() {
    let reasons = |body: &str| check(body, Some(START)).not_simulated.join("\n");
    let cycle = "G43 H1 G81 X0 Y0 Z0.4 R0.6\n";
    let first = reasons(&format!("{cycle}G0 X1 Y1 Z1\n"));
    assert!(first.contains("a canned cycle starts where"), "{first}");
    assert!(!first.contains("G28/G30"), "{first}");
    // The same after G53, and when G43 or a new work offset comes with the cycle.
    for body in [
        format!("{CLEAR}G53 G0 Z0\n{cycle}"),
        format!("G0 X0 Y0 Z1\n{cycle}"),
        format!("{CLEAR}G55\n{cycle}"),
    ] {
        let why = reasons(&body);
        assert!(why.contains("a canned cycle starts where"), "{body}: {why}");
        assert!(!why.contains("G28/G30"), "{body}: {why}");
    }
    // An axis that was lost before the cycle keeps its own reason.
    let lost = reasons(&format!("{CLEAR}G28\n{cycle}"));
    assert!(lost.contains("G28/G30"), "{lost}");
    assert!(!lost.contains("a canned cycle starts where"), "{lost}");
    // From its own work coordinates the cycle is placed and clear.
    assert_eq!(reasons(&format!("{CLEAR}{cycle}")), "");
}

#[test]
fn a_program_with_no_move_is_never_clear() {
    // The start puts the tool in the table, and nothing in the program would show it.
    for start in [START, "7,-3.75,-10.5"] {
        let col = check("", Some(start));
        assert!(!col.checked());
        let line = report::collision_line(&col);
        assert_eq!(
            line,
            "not simulated: the program has no move, so nothing was checked"
        );
    }
}

#[test]
fn nothing_is_claimed_when_no_point_was_checked() {
    // Z has no known place, so neither the way nor the end point can be checked.
    let col = check("G0 X0 Y0\n", None);
    assert!(col.checked_against.is_empty(), "{col:?}");
    let line = report::collision_line(&col);
    assert!(line.starts_with("not simulated"), "{line}");
}
