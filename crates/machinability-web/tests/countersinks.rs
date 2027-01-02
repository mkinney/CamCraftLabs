//! The angle of a countersink is that of its cone, not of the mesh, and a cone in a hole is called a
//! countersink (CamCraftLabs#1619). The parts are turned solids read by the plugin's own STEP reader
//! and the plates of `drill-points`.
//! Provenance: our own parts; a cone of included angle A leans 90 - A/2 to the face square to it.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze, cones};
use machinability_web::step;
use stepgen::Z;
use stepgen::turned::{bored, turned};

const RULE: &str = "MACH-EDGE-CHAMFER";

fn rate(text: &str) -> Analysis {
    let b = step::read(text).unwrap_or_else(|e| panic!("{e}"));
    analyze("part", &b, &Settings::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// A hole of radius `r` through 30 mm with a countersink of `angle` degrees, `wide` across.
fn sunk(r: f64, wide: f64, angle: f64) -> String {
    let deep = (wide / 2.0 - r) / (angle / 2.0).to_radians().tan();
    bored(30.0, &[(wide / 2.0, 30.0), (r, 30.0 - deep), (r, 0.0)])
}

fn odd(a: &Analysis) -> Vec<&findings::Finding> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == RULE).collect()
}

#[test]
fn the_angle_of_a_countersink_is_right_to_a_twentieth_of_a_degree() {
    let mut wrong = Vec::new();
    for angle in [60.0, 77.0, 82.0, 90.0, 100.0, 120.0] {
        // From a D1 hole to a D30 rim: a coarse mesh of a small cone, a fine one of a large cone.
        for (r, wide) in [
            (0.5, 2.0),
            (1.25, 5.0),
            (2.5, 10.0),
            (5.0, 20.0),
            (12.0, 30.0),
        ] {
            let b = step::read(&sunk(r, wide, angle)).expect("a countersunk hole");
            let cone = b.faces.iter().find(|f| f.kind == "cone").expect("the cone");
            let cos = cones::tilt_cos(&b, cone.id, Z).expect("its tilt");
            let included = 2.0 * (90.0 - cos.acos().to_degrees());
            if (included - angle).abs() > 0.05 {
                wrong.push(format!("{angle} deg, D{wide} on R{r}: {included}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_stock_countersink_is_a_tool_line_that_calls_it_one() {
    for angle in [60, 82, 90, 100, 120] {
        for (r, wide) in [(1.25, 5.0), (2.5, 10.0), (5.0, 16.0)] {
            let a = rate(&sunk(r, wide, f64::from(angle)));
            assert!(odd(&a).is_empty(), "{angle}: {:?}", odd(&a));
            assert_eq!(a.tools.len(), 1, "{angle}: {:?}", a.tools);
            let said = &a.tools[0].text;
            let start = format!("{angle} deg countersink from the top");
            assert!(said.starts_with(&start), "{said}");
            assert!(!said.contains("chamfer"), "{said}");
        }
    }
}

/// 77 degrees is 5 from the next stock tool: the cone leans 90 - 38.5 = 51.5 degrees.
#[test]
fn an_odd_countersink_is_still_a_finding_in_its_own_words() {
    let a = rate(&sunk(2.5, 10.0, 77.0));
    let found = odd(&a);
    assert_eq!(found.len(), 1, "{found:?}");
    let f = found[0];
    assert_eq!(f.severity, findings::Severity::Costly);
    assert!(f.what.contains("countersink in a hole"), "{}", f.what);
    assert!(f.what.contains("51.5 deg"), "{}", f.what);
    assert!(!f.what.contains("Outside chamfer"), "{}", f.what);
    let measured = f.why.measured.as_deref().unwrap_or_default();
    assert!(measured.contains("77 deg included tool"), "{measured}");
    // A cone does not lie flat when the part is tilted.
    let fixes: Vec<&str> = f.suggestions.iter().map(|g| g.fix.as_str()).collect();
    assert!(
        !fixes.iter().any(|g| g.starts_with("Tilt the part")),
        "{fixes:?}"
    );
    assert_eq!(fixes.len(), 2, "{fixes:?}");
}

/// The same cone on the outside of a post is a chamfer, as before.
#[test]
fn a_cone_on_an_outside_edge_is_still_a_chamfer() {
    let post = |angle: f64| {
        let deep = 2.0 / (angle / 2.0).to_radians().tan();
        turned(&[
            (0.0, 0.0),
            (20.0, 0.0),
            (20.0, 30.0 - deep),
            (18.0, 30.0),
            (0.0, 30.0),
        ])
    };
    let a = rate(&post(90.0));
    assert!(odd(&a).is_empty(), "{:?}", odd(&a));
    assert!(
        a.tools[0].text.starts_with("90 deg chamfer mill"),
        "{:?}",
        a.tools
    );
    let a = rate(&post(77.0));
    assert_eq!(odd(&a).len(), 1);
    assert!(odd(&a)[0].what.contains("chamfer on an edge"));
}

/// The end of a tube whose chamfer runs to the bore: it touches the hole, but it looks outward.
#[test]
fn a_chamfer_round_a_bore_is_no_countersink() {
    let tube = turned(&[(16.0, 0.0), (20.0, 0.0), (20.0, 26.0), (16.0, 30.0)]);
    let a = rate(&tube);
    assert!(
        a.tools[0].text.starts_with("90 deg chamfer mill"),
        "{:?}",
        a.tools
    );
}

/// The widest common drill is 32 mm (holes.rs). The rim of a D32 hole is countersunk; that of a D33
/// bore is chamfered by a tool that goes round it.
#[test]
fn the_rim_of_a_bore_wider_than_a_drill_is_a_chamfer() {
    for (r, tool) in [(16.0, "countersink"), (16.5, "chamfer mill")] {
        let a = rate(&sunk(r, 2.0 * r + 4.0, 90.0));
        let start = format!("90 deg {tool} from the top");
        assert!(a.tools[0].text.starts_with(&start), "R{r}: {:?}", a.tools);
    }
}

/// `holes` has eight blind holes with points of 90 and 118 degrees, two of them with a 90 degree
/// countersink. A drill makes the points: they are no chamfer and no countersink.
#[test]
fn the_point_of_a_blind_hole_is_neither() {
    let a = rate(include_str!("drill-points/holes.step"));
    assert!(odd(&a).is_empty(), "{:?}", odd(&a));
    let said: Vec<&str> = a.tools.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(said.len(), 2, "{said:#?}");
    for t in said {
        assert!(t.starts_with("90 deg countersink from the top"), "{t}");
    }
}
