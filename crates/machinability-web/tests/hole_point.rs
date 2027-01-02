//! The end of a blind hole (CamCraftLabs#1619): the point of a real drill gives no finding, any
//! other cone does, in words for the end of a hole, and the cone between two sizes of a stepped
//! hole is the point of the larger drill. They seed MACH-HOLE-POINT.
//! Provenance: our own parts; the angles of drills are named in cones.rs.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::turned::bored;

const RULE: &str = "MACH-HOLE-POINT";

fn rate(text: &str) -> Analysis {
    let b = step::read(text).unwrap_or_else(|e| panic!("{e}"));
    analyze("part", &b, &Settings::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn of<'a>(a: &'a Analysis, rule: &str) -> Vec<&'a findings::Finding> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == rule).collect()
}

/// How deep a cone of `angle` degrees is from the radius `from` to the radius `to`.
fn deep(from: f64, to: f64, angle: f64) -> f64 {
    (from - to) / (angle / 2.0).to_radians().tan()
}

/// A blind hole of radius `r` in a block 40 high; its wall ends at 30 in a point of `angle` degrees.
fn blind(r: f64, angle: f64) -> String {
    let tip = 30.0 - deep(r, 0.0, angle);
    bored(40.0, &[(r, 40.0), (r, 30.0), (0.0, tip)])
}

#[test]
fn the_point_of_a_real_drill_gives_nothing() {
    for angle in [90.0, 118.0, 120.0, 130.0, 135.0, 140.0] {
        for r in [1.5, 3.0, 10.0] {
            let a = rate(&blind(r, angle));
            for rule in [RULE, "MACH-EDGE-CHAMFER", "MACH-ODD-ANGLE"] {
                assert!(of(&a, rule).is_empty(), "R{r}, {angle}: {rule}");
            }
            assert!(a.tools.is_empty(), "R{r}, {angle}: {:?}", a.tools);
        }
    }
}

#[test]
fn any_other_end_is_a_finding_in_words_for_the_end_of_a_hole() {
    for angle in [30.0, 40.0, 60.0, 77.0, 82.0, 89.0, 141.0, 150.0, 170.0] {
        for r in [1.5, 3.0, 10.0] {
            let a = rate(&blind(r, angle));
            let found = of(&a, RULE);
            assert_eq!(found.len(), 1, "R{r}, {angle}: {found:?}");
            let f = found[0];
            assert_eq!(f.severity, findings::Severity::Costly);
            let says = format!("ends in a cone of {angle:.1} deg included");
            assert!(f.what.contains(&says), "{}", f.what);
            for word in ["hamfer", "ountersink"] {
                assert!(
                    !f.what.contains(word) && !f.why.text.contains(word),
                    "{f:?}"
                );
            }
            assert!(of(&a, "MACH-EDGE-CHAMFER").is_empty(), "R{r}, {angle}");
            f.validate().unwrap_or_else(|e| panic!("{e:?}"));
        }
    }
}

/// D10 down to D5: the cone of a drill between them is no countersink, a cone of 77 degrees is one
/// at an odd angle, and one of 90 degrees is cut by a countersink.
#[test]
fn the_cone_between_two_sizes_is_the_point_of_the_larger_drill() {
    let stepped = |angle: f64| {
        let low = 20.0 - deep(5.0, 2.5, angle);
        let line = [(5.0, 30.0), (5.0, 20.0), (2.5, low), (2.5, 0.0)];
        rate(&bored(30.0, &line))
    };
    for (angle, odd, tools) in [(118.0, 0, 0), (135.0, 0, 0), (77.0, 1, 0), (90.0, 0, 1)] {
        let a = stepped(angle);
        assert_eq!(of(&a, "MACH-EDGE-CHAMFER").len(), odd, "{angle}");
        assert_eq!(a.tools.len(), tools, "{angle}: {:?}", a.tools);
        assert!(of(&a, RULE).is_empty(), "{angle}");
    }
}
