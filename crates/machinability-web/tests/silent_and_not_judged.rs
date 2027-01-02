//! One hole, two checks: the cone or the wall beside it is in order, which gives no finding
//! (CamCraftLabs#1619, #1621), and the way of its drill is not proven free (CamCraftLabs#1617). The
//! stricter answer stands: the hole is "not judged", never silent. A finding of the first check
//! stays beside it.
//! Provenance: our own parts; the mesh of a wall is made coarser, much as in stepgen/coarse.rs.

#[allow(dead_code)]
mod stepgen;

use machinability::{Settings, analyze};
use machinability_web::step;
use stepgen::turned::{bored, turned};

const NOT: &str = "MACH-NOT-JUDGED";
const R: f64 = 2.5;

/// The rules that speak about the part `text`, and its number of tool lines. With `coarse`, the mesh
/// of its bore of the radius `r` has corners at 0, 100 and 200 degrees only.
fn said(text: &str, r: f64, coarse: bool) -> (Vec<String>, usize) {
    let mut b = step::read(text).expect("a part");
    let walls = b.faces.iter_mut().filter(|f| f.kind == "cylinder");
    for f in walls.filter(|_| coarse) {
        for v in &mut f.vertices {
            if (v[0].hypot(v[1]) - r).abs() > 1e-6 {
                continue;
            }
            let turn = v[1].atan2(v[0]).to_degrees().rem_euclid(360.0);
            let at = [200.0, 100.0, 0.0].into_iter().find(|a| *a <= turn + 1e-6);
            let (sin, cos) = at.unwrap_or(0.0).to_radians().sin_cos();
            (v[0], v[1]) = (r * cos, r * sin);
        }
        let v = f.vertices.clone();
        f.triangles
            .retain(|t| v[t[0]] != v[t[1]] && v[t[1]] != v[t[2]] && v[t[2]] != v[t[0]]);
    }
    let a = analyze("part", &b, &Settings::default()).expect("an analysis");
    let rules = a.report.findings.iter().map(|f| f.rule_id.clone());
    let about = [
        NOT,
        "MACH-UNDERCUT",
        "MACH-EDGE-CHAMFER",
        "MACH-HOLE-POINT",
        "MACH-HOLE-SMALL",
        "MACH-THIN-CYL-WALL",
    ];
    let rules = rules.filter(|r| about.contains(&r.as_str())).collect();
    (rules, a.tools.len())
}

fn deep(r: f64, angle: f64) -> f64 {
    r / (angle / 2.0).to_radians().tan()
}

/// A countersink of 90 degrees is a tool line and no finding.
#[test]
fn a_countersink_does_not_silence_the_hole_under_it() {
    let part = bored(12.0, &[(5.0, 12.0), (R, 9.5), (R, 0.0)]);
    assert_eq!(said(&part, R, false), (vec![], 1));
    assert_eq!(said(&part, R, true), (vec![NOT.into()], 1));
}

/// The point of a drill, 118 degrees, is no finding. One of 77 is, and stays one.
#[test]
fn the_point_of_a_drill_does_not_silence_its_hole() {
    let part = |angle: f64| bored(20.0, &[(R, 20.0), (R, 10.0), (0.0, 10.0 - deep(R, angle))]);
    assert_eq!(said(&part(118.0), R, false), (vec![], 0));
    assert_eq!(said(&part(118.0), R, true), (vec![NOT.into()], 0));
    let (mut odd, _) = said(&part(77.0), R, true);
    odd.sort();
    assert_eq!(odd, ["MACH-HOLE-POINT", NOT]);
}

/// The wall of 1.00 mm between a bore and the round outside is at the limit, and no finding.
#[test]
fn a_good_tube_wall_does_not_silence_its_bore() {
    let part = turned(&[(R, 0.0), (R + 1.0, 0.0), (R + 1.0, 8.0), (R, 8.0)]);
    assert_eq!(said(&part, R, false), (vec![], 0));
    assert_eq!(said(&part, R, true), (vec![NOT.into()], 0));
}

/// A hole of D2.5 is no small one.
#[test]
fn the_limit_of_small_holes_does_not_silence_one_at_it() {
    let part = bored(8.0, &[(1.25, 8.0), (1.25, 0.0)]);
    assert_eq!(said(&part, 1.25, false), (vec![], 0));
    assert_eq!(said(&part, 1.25, true), (vec![NOT.into()], 0));
}
