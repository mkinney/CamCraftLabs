//! The wall of a hole is no inside corner (CamCraftLabs#1081), whatever surface the file gives it: a
//! torus in the bend of a bore, B-spline faces round a through hole. Through the browser reader and
//! the whole check. Provenance: our own test geometry (tests/bored).

mod bored;
// The STEP writer of machinability-web's tests; what this file does not use is dead code here.
#[allow(dead_code)]
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use bored::{Piece, bent_bore, plate, quarters, slot};
use machinability::brep::Brep;
use machinability_web::step;
use mold::{Settings, check};
use std::f64::consts::PI;

const PP: (&str, &str) = ("injection", "pp");
const CASTING: (&str, &str) = ("gravity-permanent", "aluminium-a356");
const RUBBER: (&str, &str) = ("rubber", "rubber");
const ROTO: (&str, &str) = ("rotational", "hdpe");

/// Each rule that has a least corner radius, with a process that asks for it.
const RULES: [((&str, &str), &str); 5] = [
    (PP, "MOLD-CORNER"),
    (CASTING, "CAST-FILLET"),
    (CASTING, "CAST-JUNCTION"),
    (RUBBER, "RUBBER-CORNER"),
    (ROTO, "ROTO-CORNER"),
];

/// What `rule` says of the part, pulled along z.
fn said(b: &Brep, (process, material): (&str, &str), rule: &str) -> Vec<String> {
    let s = Settings {
        process: process.into(),
        material: material.into(),
        pull: [0.0, 0.0, 1.0],
        ..Settings::default()
    };
    let all = check("part.step", b, &s).expect("check").report.findings;
    let of_rule = all.into_iter().filter(|f| f.rule_id == rule);
    of_rule.map(|f| f.what).collect()
}

/// The part, when the volume of its mesh is `want` within 1 %: the test solids are what they say.
fn read(text: &str, want: f64) -> Brep {
    let b = step::read(text).expect("the solid");
    let mut six = 0.0;
    for f in &b.faces {
        for t in &f.triangles {
            let [p, q, r] = t.map(|i| f.vertices[i]);
            six += p[0] * (q[1] * r[2] - q[2] * r[1])
                + p[1] * (q[2] * r[0] - q[0] * r[2])
                + p[2] * (q[0] * r[1] - q[1] * r[0]);
        }
    }
    let got = six / 6.0;
    assert!((got - want).abs() < 0.01 * want, "volume {got}, not {want}");
    b
}

#[test]
fn a_bent_bore_has_no_inside_corner() {
    for r in [0.8, 1.5, 2.0, 3.0] {
        for bend in [6.0_f64, 11.0] {
            let half = r + 2.0;
            let block = (bend + 5.0 + half).powi(2) * 2.0 * half;
            let bore = PI * r * r * (10.0 + bend * PI / 2.0);
            let b = read(&bent_bore(r, bend, 2.0), block - bore);
            for (process, rule) in RULES.into_iter().take(3) {
                let hits = said(&b, process, rule);
                assert!(hits.is_empty(), "r{r} bend {bend} {rule}: {hits:?}");
            }
        }
    }
}

fn plate_of(outline: &[Piece], hole: f64) -> Brep {
    read(&plate(4.0, outline), (2500.0 - hole) * 4.0)
}

/// Each finding is that of the plate without a hole: its outside corners are sharp, which powder and
/// rubber do not like. A round is named by its radius, "R1.25".
#[test]
fn a_hole_of_freeform_faces_has_no_inside_corner() {
    let mut parts = vec![("ellipse".to_string(), quarters(1.2, 0.8), PI * 0.96)];
    for r in [0.4, 0.8, 1.2, 1.25, 1.5] {
        let area = PI * r * r;
        parts.push((format!("halves of {r}"), slot(r, 0.0), area));
        parts.push((format!("quarters of {r}"), quarters(r, r), area));
    }
    for (name, outline, area) in parts {
        let b = plate_of(&outline, area);
        for (process, rule) in RULES {
            let hits = said(&b, process, rule);
            let round: Vec<_> = hits.iter().filter(|w| w.contains(" R")).collect();
            assert!(round.is_empty(), "{name} {rule}: {round:?}");
        }
        for (process, rule) in RULES.into_iter().take(3) {
            let hits = said(&b, process, rule);
            assert!(hits.is_empty(), "{name} {rule}: {hits:?}");
        }
    }
}

/// The end of a slot turns by 180 degrees: it is an inside radius, as it is with cylinders.
#[test]
fn the_ends_of_a_freeform_slot_are_inside_corners() {
    let r = 0.6;
    let hits = said(
        &plate_of(&slot(r, 10.0), PI * r * r + 20.0 * r),
        PP,
        "MOLD-CORNER",
    );
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits.iter().all(|w| w.contains("0.60")), "{hits:?}");
}
