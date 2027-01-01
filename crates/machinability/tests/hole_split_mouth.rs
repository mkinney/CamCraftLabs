//! A hole that opens on a flat face which the file has in two pieces: the second piece is the mouth
//! too, and no side (MACH-HOLE-EDGE, CamCraftLabs#1618). Provenance: our own tests.

#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/shapes.rs"]
mod shapes;

use drilled::{Cut, flat, strips};
use machinability::{Settings, analyze};

fn walls(high: f64) -> Vec<String> {
    // D6 through a block 15 high, 0.25 from x = 0, where the next piece starts.
    let left = flat([-20.0, 0.0], 15.0, Cut::Hole([-3.25, 0.0], 6.0));
    let right = flat([0.0, 20.0], high, Cut::None);
    let a = analyze("part", &strips(&[left, right], 30.0), &Settings::default());
    let a = a.expect("the part is analysed");
    assert!(a.not_measured.is_empty());
    let all = a.report.findings.into_iter();
    all.filter(|f| f.rule_id == "MACH-HOLE-EDGE")
        .map(|f| f.why.measured.expect("measured"))
        .collect()
}

#[test]
fn a_mouth_face_in_two_pieces_is_no_side() {
    assert_eq!(walls(15.0), Vec::<String>::new());
    // Where the second piece is lower there is a side, and the wall is thin.
    assert_eq!(walls(5.0), ["web 0.25 mm"]);
}
