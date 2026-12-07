//! Tests of the Grbl simulator reader and of the comparison built on it, with
//! hand-written simulator output (positions in steps, 250 steps per mm).

use super::*;
use crate::readback::{IssueKind, NoiseList, WINDOW_SEGMENTED, compare_with};

const NC: &str = "G21 G90\nG0 X0 Y0 Z5\nG1 X10 F300\nG2 X20 Y10 I10 J0\n(note)\nG1 X20\n";

/// What the simulator prints for NC: an arc comes as several small blocks.
const BLOCKS: &str = "0, 0, 1250, 0.000000\n2500, 0, 1250, 1229.1\n3000, 400, 1250, 3000.0\n\
                      4000, 1500, 1250, 3000.0\n5000, 2500, 1250, 3000.0\n";
const RESP: &str = "Grbl 1.1h ['$' for help]\nok\nok\nok\nok\nok\nok\n[MSG:Pgm End]\n";

fn run(nc: &str, resp: &str, blocks: &str) -> crate::readback::Report {
    let canon = parse(nc, resp, blocks, 1.0);
    compare_with(nc, &canon, &NoiseList::default(), 0.006, WINDOW_SEGMENTED)
}

#[test]
fn positions_in_steps_become_mm() {
    let r = parse(NC, RESP, BLOCKS, 1.0);
    assert_eq!(r.moves.len(), 5);
    assert_eq!(r.moves[1].end[..3], [10.0, 0.0, 5.0]);
    assert!(r.errors.is_empty());
}

#[test]
fn matching_run_has_no_issue() {
    let rep = run(NC, RESP, BLOCKS);
    assert_eq!(
        rep.expected, 3,
        "the move to the same place is not expected"
    );
    assert_eq!(rep.matched, 3);
    assert!(rep.issues.is_empty(), "{:?}", rep.issues);
}

#[test]
fn a_move_that_ends_elsewhere_is_missing() {
    // Seeded fault: the simulator ends the arc 1 mm away from the program.
    let blocks = BLOCKS.replace("5000, 2500", "5250, 2500");
    let rep = run(NC, RESP, &blocks);
    assert!(
        rep.issues
            .iter()
            .any(|i| i.kind == IssueKind::Missing && i.line == Some(4)),
        "{:?}",
        rep.issues
    );
}

#[test]
fn an_error_response_is_tied_to_its_line() {
    // The fourth answer is for line 4 (the arc).
    let resp = "ok\nok\nok\nerror:35\nok\nok\n";
    let r = parse(NC, resp, BLOCKS, 1.0);
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].message, "error:35");
    assert_eq!(r.errors[0].block, "G2 X20 Y10 I10 J0");
    let rep = compare_with(NC, &r, &NoiseList::default(), 0.006, WINDOW_SEGMENTED);
    let e = rep
        .issues
        .iter()
        .find(|i| i.kind == IssueKind::InterpreterError)
        .unwrap();
    assert_eq!(e.line, Some(4));
    assert_eq!(e.noise, None);
}

#[test]
fn too_few_responses_are_an_error() {
    let r = parse(NC, "ok\nok\n", BLOCKS, 1.0);
    assert!(r.errors.iter().any(|e| e.message.starts_with("harness:")));
}

#[test]
fn noise_list_explains_a_known_error() {
    let noise = NoiseList::from_toml(
        "[[noise]]\nid = \"m6\"\nmessage = \"error:20\"\ncode = \"M6\"\nclass = \"dialect\"\nreason = \"x\"\n",
    )
    .unwrap();
    let nc = "G21\nT1 M6\n";
    let r = parse(nc, "ok\nerror:20\n", "", 1.0);
    let rep = compare_with(nc, &r, &noise, 0.006, WINDOW_SEGMENTED);
    assert_eq!(rep.issues[0].noise.as_deref(), Some("m6"));
}

/// The validator prints a row only where its position changes. A program that
/// names X0 Y0 while the machine is already there must not use up the next
/// row (found on a slot golden: `G0 Z5`, `G0 X0 Y0`, `G0 X0 Y0 Z2`).
#[test]
fn a_move_to_the_place_already_reached_uses_no_row() {
    let nc = "G21 G90\nG0 Z5\nG0 X0 Y0\nG0 X0 Y0 Z2\nG1 X60 Z-3 F100\n";
    let blocks = "0, 0, 1250, 0\n0, 0, 500, 0\n15000, 0, -750, 0\n";
    let rep = run(nc, "ok\nok\nok\nok\nok\n", blocks);
    assert_eq!(rep.expected, 4);
    assert_eq!(rep.matched, 4);
    assert!(rep.issues.is_empty(), "{:?}", rep.issues);
}

/// The same shortcut must not hide a move that the interpreter did not make.
#[test]
fn a_move_to_another_place_is_still_missing() {
    let nc = "G21 G90\nG0 Z5\nG0 X0 Y0 Z2\n";
    let rep = run(nc, "ok\nok\nok\n", "0, 0, 1250, 0\n");
    assert!(
        rep.issues
            .iter()
            .any(|i| i.kind == IssueKind::Missing && i.line == Some(3)),
        "{:?}",
        rep.issues
    );
}

/// The shipped noise list loads, names error 20 only, and explains the codes of
/// the other controls without hiding a real error (error 3 on an M6 line, or
/// error 20 on a plain move, stays an issue).
#[test]
fn shipped_noise_list_is_narrow() {
    let noise = NoiseList::from_toml(include_str!("../../../pilot/grbl-noise.toml")).unwrap();
    assert!(!noise.items.is_empty());
    assert!(noise.items.iter().all(|n| n.message == "error:20"));
    let rep = |nc: &str, resp: &str| {
        let r = parse(nc, resp, "", 1.0);
        compare_with(nc, &r, &noise, 0.006, WINDOW_SEGMENTED)
    };
    let known = rep(
        "T1 M6\nG99\nG81 X1 Z-1 R1 F10\n",
        "error:20\nerror:20\nerror:20\n",
    );
    assert!(
        known.issues.iter().all(|i| i.noise.is_some()),
        "{:?}",
        known.issues
    );
    let other = rep("T1 M6\n", "error:3\n");
    assert_eq!(other.issues[0].noise, None);
    let plain = rep("G1 X1 F10\n", "error:20\n");
    assert_eq!(plain.issues[0].noise, None);
}

#[test]
fn inch_programs_are_scaled() {
    assert!((unit_scale("G20\nG0 X1\n") - 1.0 / 25.4).abs() < 1e-12);
    assert_eq!(unit_scale("G21\nG0 X1\n"), 1.0);
}
