//! A hole whose rim is too coarse in the mesh is not judged, and never "will fail"
//! (CamCraftLabs#1617). Our own STEP reader makes no such mesh, so these tests coarsen one. They seed
//! MACH-NOT-JUDGED.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::brep::Brep;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::plate::{Bar, plate};

/// A plate 24 x 24 x 10 with a D5 hole in its middle whose mesh has corners at the angles `at`
/// (degrees) only.
fn coarse(at: &[f64], bars: &[Bar]) -> Brep {
    let text = plate([24.0, 24.0, 10.0], &[(12.0, 12.0, 2.5)], bars);
    let mut b = step::read(&text).expect("the plate");
    for f in &mut b.faces {
        for v in &mut f.vertices {
            let (x, y) = (v[0] - 12.0, v[1] - 12.0);
            if (x.hypot(y) - 2.5).abs() > 1e-6 {
                continue;
            }
            let turn = y.atan2(x).to_degrees().rem_euclid(360.0);
            let near = at.iter().rev().find(|a| **a <= turn + 1e-6);
            let (sin, cos) = near.expect("a corner at 0").to_radians().sin_cos();
            (v[0], v[1]) = (12.0 + 2.5 * cos, 12.0 + 2.5 * sin);
        }
        let v = f.vertices.clone();
        f.triangles
            .retain(|t| v[t[0]] != v[t[1]] && v[t[1]] != v[t[2]] && v[t[2]] != v[t[0]]);
    }
    b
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
