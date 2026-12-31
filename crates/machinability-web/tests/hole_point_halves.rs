//! One end of a hole is one finding, also when the file writes its wall and its cone in halves
//! (CamCraftLabs#1619), and two ends are two.
//! Provenance: our own parts.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::halves::turned_in_halves;
use stepgen::turned::turned;

/// The faces that each finding about the end of a hole marks, and the points that the rule costs.
fn ends(text: &str) -> (Vec<usize>, f64) {
    let b = step::read(text).expect("a part");
    let a: Analysis = analyze("part", &b, &Settings::default()).expect("an analysis");
    let marks = a.marks.iter().filter(|m| m.rule_id == "MACH-HOLE-POINT");
    let cost = a.deductions.iter().find(|d| d.rule_id == "MACH-HOLE-POINT");
    (
        marks.map(|m| m.faces.len()).collect(),
        cost.map_or(0.0, |d| d.points),
    )
}

/// How deep a cone of 77 degrees on a hole of D6 is.
fn tip() -> f64 {
    3.0 / 38.5_f64.to_radians().tan()
}

/// A D6 blind hole, 10 deep, that ends in a cone of 77 degrees.
#[test]
fn a_cone_in_halves_is_one_end() {
    let line = [
        (20.0, 0.0),
        (20.0, 40.0),
        (3.0, 40.0),
        (3.0, 30.0),
        (0.0, 30.0 - tip()),
        (0.0, 0.0),
    ];
    let (whole, points) = ends(&turned(&line));
    assert_eq!(whole, [1]);
    // Both halves are marked, and the rule costs what it costs for whole faces.
    assert_eq!(ends(&turned_in_halves(&line)), (vec![2], points));
}

/// The same hole from the top and from below, on one axis.
#[test]
fn two_blind_holes_on_one_axis_have_two_ends() {
    let line = [
        (0.0, 10.0 + tip()),
        (3.0, 10.0),
        (3.0, 0.0),
        (20.0, 0.0),
        (20.0, 40.0),
        (3.0, 40.0),
        (3.0, 30.0),
        (0.0, 30.0 - tip()),
    ];
    assert_eq!(ends(&turned(&line)).0, [1, 1]);
    assert_eq!(ends(&turned_in_halves(&line)).0, [2, 2]);
}
