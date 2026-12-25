//! What the exact edge normals change in the findings (CamCraftLabs#1081), through the browser
//! reader and the whole check: a feather edge of a rubber part stays a knife edge, a small outside
//! crease is no inside corner, and a small inside crease is one, however the face bends on.
//! Provenance: our own test geometry, stored under data/mold or written by the stepgen module of
//! machinability-web's tests.

// The STEP writer of machinability-web's tests; what this file does not use is dead code here.
#[allow(dead_code)]
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use findings::Finding;
use machinability::brep::Brep;
use machinability_web::step;
use mold::topo::{is_concave_edge, is_sharp_edge, pair};
use mold::{Settings, check};
use std::path::PathBuf;
use stepgen::freeform::{Edge, extruded};

fn read(file: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    step::read(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn findings(b: &Brep, s: &Settings) -> Vec<Finding> {
    check("part.step", b, s).expect("check").report.findings
}

/// Two lips of 0 and 0.57 degrees: the normals at the edge are opposite, which is no tangent edge.
#[test]
fn a_feather_edge_of_a_rubber_part_is_a_knife_edge() {
    let rubber = Settings {
        process: "rubber".into(),
        material: "rubber".into(),
        ..Settings::default()
    };
    for stem in ["q1081_feather_0", "q1081_feather_057"] {
        let found = findings(&read(&format!("freeform/{stem}.step")), &rubber);
        assert!(
            found.iter().any(|f| f.rule_id == "RUBBER-KNIFE-EDGE"),
            "{stem}: no knife edge"
        );
    }
}

/// The hole F51 widens into the cone F52 by 1.2 degrees: a sharp edge, on the outside. The mesh
/// next to it leans by more than that and calls it an inside one.
#[test]
fn a_hole_that_widens_by_little_has_no_inside_corner() {
    let b = read("make/pin-clean.halves.step");
    let edges: Vec<_> = b
        .edges
        .iter()
        .filter(|e| e.faces.contains(&51) && e.faces.contains(&52))
        .collect();
    assert!(!edges.is_empty(), "the edge of F51 and F52");
    for e in edges {
        let (x, y) = pair(&b, e).expect("two faces");
        assert!(is_sharp_edge(e, x, y));
        assert!(!is_concave_edge(e, x, y));
    }
    let bad: Vec<_> = findings(&b, &Settings::default())
        .into_iter()
        .filter(|f| f.rule_id == "MOLD-CORNER" && f.what.contains("F51"))
        .map(|f| f.what)
        .collect();
    assert!(bad.is_empty(), "{bad:?}");
}

/// A flat into a cubic Bezier face that leaves it by 1.5 to 8 degrees, with nine bends each: each
/// crease up is an inside corner and none down is. By the mesh, 30 of the 45 up and 11 of the 45
/// down gave an inside corner.
#[test]
fn a_crease_into_a_bent_face_is_an_inside_corner_only_when_it_goes_up() {
    for (side, up) in [(1.0, true), (-1.0, false)] {
        for deg in [1.5_f64, 2.0, 3.0, 5.0, 8.0] {
            for bend in [-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0] {
                let k = side * deg.to_radians().tan();
                let end = [12.0, 0.0, 12.0 * k + 2.0 * bend];
                let curve = vec![
                    end,
                    [8.0, 0.0, 8.0 * k + bend],
                    [4.0, 0.0, 4.0 * k],
                    [0.0; 3],
                ];
                let text = extruded(
                    -10.0,
                    10.0,
                    &[
                        Edge::Line([0.0; 3], [-8.0, 0.0, 0.0]),
                        Edge::Line([-8.0, 0.0, 0.0], [-8.0, 0.0, -8.0]),
                        Edge::Line([-8.0, 0.0, -8.0], [12.0, 0.0, -8.0]),
                        Edge::Line([12.0, 0.0, -8.0], end),
                        Edge::Curve(curve),
                    ],
                );
                let b = step::read(&text).expect("the solid");
                let corner = findings(&b, &Settings::default())
                    .iter()
                    .any(|f| f.rule_id == "MOLD-CORNER" && f.what.contains("inside"));
                assert_eq!(corner, up, "{deg} degrees, bend {bend}, up {up}");
            }
        }
    }
}
