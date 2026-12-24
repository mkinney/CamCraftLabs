//! MACH-CBORE (CamCraftLabs#640): a counterbore that does not fit the socket head cap screw its
//! clearance hole names. The examples of the issue on a counterbored hole made face by face.

use findings::{Finding, Severity};
use machinability::brep::{Brep, Edge, Face};
use machinability::cbore::{self, Screw, Verdict};
use machinability::rules::rules;
use std::f64::consts::PI;

const TOP: f64 = 20.0;

fn ring(r: f64, z: f64) -> Vec<[f64; 3]> {
    (0..8)
        .map(|i| {
            let a = f64::from(i) * PI / 4.0;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}

fn face(id: usize, kind: &str, normal: [f64; 3], vertices: Vec<[f64; 3]>) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 1.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles: Vec::new(),
    }
}

fn wall(id: usize, r: f64, z0: f64, z1: f64) -> Face {
    let mut f = face(id, "cylinder", [0.0, 0.0, 0.0], ring(r, z0));
    f.vertices.extend(ring(r, z1));
    f.area = 2.0 * PI * r * (z1 - z0);
    f.origin = Some([0.0, 0.0, z0]);
    f.axis = Some([0.0, 0.0, 1.0]);
    f.radius = Some(r);
    f.concave = Some(true);
    f
}

fn edge(a: usize, b: usize, r: f64, z: f64) -> Edge {
    Edge {
        faces: vec![a, b],
        line: false,
        a: [r, 0.0, z],
        b: [r, 0.0, z],
        mid: [-r, 0.0, z],
        normals: None,
    }
}

/// A through hole D`hole` from z 0 up to a step at z `TOP - depth`, then a counterbore D`dia`
/// `depth` deep up to the top face at z `TOP`. Faces: 0 top, 1 counterbore wall, 2 step,
/// 3 clearance hole wall, 4 bottom.
fn part(hole: f64, dia: f64, depth: f64) -> Brep {
    let (r, rr, zs) = (hole / 2.0, dia / 2.0, TOP - depth);
    let mut step = face(2, "plane", [0.0, 0.0, 1.0], ring(rr, zs));
    step.vertices.extend(ring(r, zs));
    Brep {
        volume: 1.0,
        faces: vec![
            face(0, "plane", [0.0, 0.0, 1.0], ring(2.0 * rr, TOP)),
            wall(1, rr, zs, TOP),
            step,
            wall(3, r, 0.0, zs),
            face(4, "plane", [0.0, 0.0, -1.0], ring(2.0 * rr, 0.0)),
        ],
        edges: vec![
            edge(0, 1, rr, TOP),
            edge(1, 2, rr, zs),
            edge(2, 3, r, zs),
            edge(3, 4, r, 0.0),
        ],
    }
}

fn findings(b: &Brep) -> Vec<Finding> {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    cbore::check(&r, b, &[])
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|h| h.finding)
        .collect()
}

#[test]
fn the_counterbore_is_found_with_its_sizes() {
    let c = cbore::find(&part(6.4, 11.25, 6.5));
    assert_eq!(c.len(), 1);
    assert!((c[0].hole - 6.4).abs() < 1e-9);
    assert!((c[0].dia - 11.25).abs() < 1e-9);
    assert!((c[0].depth - 6.5).abs() < 1e-9);
    assert_eq!(c[0].faces, vec![1, 2]);
}

#[test]
fn m6_table_sizes_6_5_deep_pass() {
    assert!(findings(&part(6.4, 11.25, 6.5)).is_empty());
    // the normal-fit clearance hole too
    assert!(findings(&part(6.8, 11.25, 6.0)).is_empty());
}

#[test]
fn a_d10_counterbore_over_d6_6_is_a_note_naming_m6() {
    let f = findings(&part(6.6, 10.0, 6.5));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].rule_id, "MACH-CBORE");
    assert_eq!(f[0].severity, Severity::Note);
    assert!(
        f[0].what
            .contains("D10.00 counterbore over a D6.60 clearance hole"),
        "{}",
        f[0].what
    );
    assert!(f[0].why.text.contains("If this is for a cap screw (M6)"));
    assert!(f[0].why.text.contains("D11.25"));
    assert_eq!(f[0].why.limit.as_deref(), Some("D11.25 mm +/- 0.25 for M6"));
    assert!(!f[0].why.text.contains("also"), "{}", f[0].why.text);
}

#[test]
fn a_counterbore_both_too_small_and_too_shallow_says_both_in_one_note() {
    let f = findings(&part(6.6, 10.0, 3.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].why
            .text
            .contains("It is also 3.0 mm deep, less than the 6.0 mm head."),
        "{}",
        f[0].why.text
    );
}

#[test]
fn an_m8_counterbore_3_deep_is_too_shallow_for_the_head() {
    let f = findings(&part(8.4, 14.25, 3.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, Severity::Note);
    assert_eq!(f[0].why.measured.as_deref(), Some("3.0 mm deep"));
    assert_eq!(f[0].why.limit.as_deref(), Some("at least 8.0 mm (M8 head)"));
    assert!(f[0].why.text.contains("stands above the face"));
}

#[test]
fn a_d22_bearing_bore_over_d15_is_no_screw_counterbore() {
    assert!(findings(&part(15.0, 22.0, 6.0)).is_empty());
}

#[test]
fn an_inch_counterbore_is_checked_against_the_inch_table() {
    // 1/4-inch: close 17/64 (0.266 in), counterbore 7/16 (0.438 in), head 1/4 in
    let ok = part(0.266 * 25.4, 0.438 * 25.4, 7.0);
    assert!(findings(&ok).is_empty());
    let f = findings(&part(0.266 * 25.4, 10.0, 7.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].why.text.contains("1/4-inch"), "{}", f[0].why.text);
}

#[test]
fn a_step_that_faces_away_is_not_a_counterbore() {
    // the same two bores with the step turned over: the wide bore is behind the step
    let mut b = part(6.4, 11.25, 6.5);
    if let Some(f) = b.faces.get_mut(2) {
        f.normal = [0.0, 0.0, -1.0];
    }
    assert!(cbore::find(&b).is_empty());
}

#[test]
fn both_tables_load_with_every_screw_in_mm() {
    let t = cbore::screws().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.screws.len(), 36);
    for w in &t.screws {
        assert!(
            w.close < w.normal && w.normal < w.cbore && w.head > 0.0,
            "{w:?}"
        );
    }
    // the numbers that CamCraftLabs#640 read from the page
    let row = |name: &str| t.screws.iter().find(|w| w.name == name).cloned();
    let sizes = |w: Screw| [w.close, w.normal, w.cbore, w.head];
    assert_eq!(row("M6").map(sizes), Some([6.4, 6.8, 11.25, 6.0]));
    assert_eq!(row("M8").map(sizes), Some([8.4, 8.8, 14.25, 8.0]));
    let ten = t.screws.iter().find(|w| w.name == "#10");
    assert!(ten.is_some_and(|w| (w.cbore - 0.375 * 25.4).abs() < 1e-9));
    let shallow = cbore::Counterbore {
        hole: 8.4,
        dia: 14.25,
        depth: 3.0,
        faces: Vec::new(),
        hole_faces: Vec::new(),
        at: [0.0; 3],
    };
    assert!(matches!(cbore::judge(&t, &shallow), Verdict::Shallow(w) if w.name == "M8"));
}
