//! A hole whose rim is too coarse in the mesh is not judged, and never "will fail"
//! (CamCraftLabs#1617). Our own STEP reader makes no such mesh, so these tests coarsen one. They seed
//! MACH-NOT-JUDGED.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::brep::Brep;
use machinability::outlook::Kind;
use machinability::rotate;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::coarse;
use stepgen::plate::Bar;

/// The plate with corners of its hole at the angles `at` only.
fn coarse(at: &[f64], bars: &[Bar]) -> Brep {
    coarse::coarse(step::read(&coarse::text(bars)).expect("the plate"), at)
}

fn rate(b: &Brep) -> Analysis {
    analyze("part", b, &Settings::default()).expect("an analysis")
}

fn of<'a>(a: &'a Analysis, rule: &str) -> Vec<&'a findings::Finding> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == rule).collect()
}

/// A bar over the hole, 1 mm inside its circle.
const BAR: Bar = ([13.5, 11.0, 12.0], [15.0, 13.0, 14.0]);

/// Corners at 0, 100 and 200 degrees: the flat from 200 to 360 comes to 0.17 of the radius. The hole
/// is said to be not judged, once, with no points, and is no undercut, bar or no bar.
#[test]
fn a_rim_of_three_flats_is_not_judged() {
    for bars in [&[][..], &[BAR]] {
        let a = rate(&coarse(&[0.0, 100.0, 200.0], bars));
        let said = of(&a, "MACH-NOT-JUDGED");
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].severity, Severity::Note);
        assert!(said[0].what.contains("D5.00"), "{}", said[0].what);
        said[0].validate().unwrap_or_else(|e| panic!("{e:?}"));
        let walls = of(&a, "MACH-UNDERCUT");
        let wall = walls.iter().find(|f| f.what.contains("cylinder face"));
        assert!(wall.is_none(), "{wall:?}");
        let points = a.deductions.iter().find(|d| d.rule_id == "MACH-NOT-JUDGED");
        assert_eq!(points.map(|d| d.points), Some(0.0));
    }
}

/// Six even flats come to 0.87 of the radius, far deeper than any limit in percent: the hole is
/// drilled, and the bar over it is found.
#[test]
fn a_rim_of_six_flats_is_judged() {
    let at = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0];
    let free = rate(&coarse(&at, &[]));
    assert!(of(&free, "MACH-NOT-JUDGED").is_empty());
    assert!(of(&free, "MACH-UNDERCUT").is_empty());
    let barred = rate(&coarse(&at, &[BAR]));
    assert!(of(&barred, "MACH-NOT-JUDGED").is_empty());
    let walls = of(&barred, "MACH-UNDERCUT");
    let wall = walls.iter().find(|f| f.what.contains("cylinder face"));
    assert!(wall.is_some_and(|f| f.severity == Severity::WillFail));
}

/// The D1.5 hole of `pin-clean.halves` widens in a cone that ends on a round bore: four corners of
/// that rim lie at one level, and the lines between them are no flats. Every hole of the file is
/// judged.
#[test]
fn the_rim_of_a_cone_on_a_bore_is_no_ring() {
    let text = include_str!("../../../data/mold/make/pin-clean.halves.step");
    let a = rate(&step::read(text).expect("pin-clean.halves"));
    let said = of(&a, "MACH-NOT-JUDGED");
    assert!(said.is_empty(), "{said:?}");
}

/// Two D8 holes that cross at one level: the sides of the lower bore just touch the circle of the
/// upright one, and the mesh draws them a little inside it. The upright hole is judged, and free.
#[test]
fn a_hole_through_a_bore_of_its_own_size_is_judged() {
    let text = include_str!("../../../data/machinability/parts/cross_holes.step");
    let wide = Settings {
        tool_min_radius: 8.0,
        ..Settings::default()
    };
    let part = step::read(text).expect("cross_holes");
    let a = analyze("part", &part, &wide).expect("an analysis");
    let said = of(&a, "MACH-NOT-JUDGED");
    assert!(said.is_empty(), "{said:?}");
    let walls = of(&a, "MACH-UNDERCUT");
    for upright in ["cylinder face 0", "cylinder face 1"] {
        let wall = walls.iter().find(|f| f.what.contains(upright));
        assert!(wall.is_none(), "{wall:?}");
    }
}

/// A plate under a loose block of its own size: from the top no tool gets to the plate, and with the
/// bottom and the right side up one does. That makes the part "costly, but possible" only when its hole was
/// judged; else nobody knows, and the verdict names just that rule (CamCraftLabs#1644).
#[test]
fn a_part_with_a_hole_that_was_not_judged_is_not_said_to_be_possible() {
    let bar: Bar = ([0.0, 0.0, 20.0], [24.0, 24.0, 30.0]);
    let fine = || step::read(&coarse::text(&[bar])).expect("the plate");
    for (b, kind, open) in [
        (fine(), Kind::Possible, &[][..]),
        (
            coarse(&[0.0, 100.0, 200.0], &[bar]),
            Kind::NotKnown,
            &["Hole that was not judged"],
        ),
    ] {
        let a = rotate::rate("part", &b, &Settings::default()).expect("an analysis");
        let o = a.outlook.as_ref().expect("a finding stops the part");
        assert_eq!(o.kind, kind, "{}", a.verdict);
        assert_eq!(o.open, open, "{}", a.verdict);
        assert_eq!(a.score > 39.0, kind == Kind::Possible, "{}", a.score);
    }
}
