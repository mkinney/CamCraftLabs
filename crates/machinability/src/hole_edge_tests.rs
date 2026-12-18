//! Unit tests of MACH-HOLE-EDGE (CamCraftLabs#612): the examples of the issue, a block
//! 60 x 40 x 15 with D6 through holes.
use super::*;
use crate::brep::{Edge, Face};
use crate::rules::rules;

fn plane(id: usize, normal: V, vertices: [V; 4]) -> Face {
    Face {
        id,
        kind: "plane".to_string(),
        area: 1.0,
        normal,
        origin: Some(vertices[0]),
        axis: None,
        radius: None,
        concave: None,
        vertices: vertices.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// The six sides of the block 60 x 40 x 15, outward normals; faces 0 to 5 (0 is x = 0).
fn block() -> Vec<Face> {
    let (x, y, z) = (60.0, 40.0, 15.0);
    vec![
        plane(
            0,
            [-1.0, 0.0, 0.0],
            [[0.0, 0.0, 0.0], [0.0, y, 0.0], [0.0, y, z], [0.0, 0.0, z]],
        ),
        plane(
            1,
            [1.0, 0.0, 0.0],
            [[x, 0.0, 0.0], [x, y, 0.0], [x, y, z], [x, 0.0, z]],
        ),
        plane(
            2,
            [0.0, -1.0, 0.0],
            [[0.0, 0.0, 0.0], [x, 0.0, 0.0], [x, 0.0, z], [0.0, 0.0, z]],
        ),
        plane(
            3,
            [0.0, 1.0, 0.0],
            [[0.0, y, 0.0], [x, y, 0.0], [x, y, z], [0.0, y, z]],
        ),
        plane(
            4,
            [0.0, 0.0, -1.0],
            [[0.0, 0.0, 0.0], [x, 0.0, 0.0], [x, y, 0.0], [0.0, y, 0.0]],
        ),
        plane(
            5,
            [0.0, 0.0, 1.0],
            [[0.0, 0.0, z], [x, 0.0, z], [x, y, z], [0.0, y, z]],
        ),
    ]
}

/// A D6 through hole along Z at (x, y), as one whole concave cylinder face.
fn hole(id: usize, x: f64, y: f64) -> Face {
    let r = 3.0;
    let vertices: Vec<V> = (0..16)
        .flat_map(|i| {
            let a = i as f64 * std::f64::consts::TAU / 16.0;
            let (px, py) = (x + r * a.cos(), y + r * a.sin());
            [[px, py, 0.0], [px, py, 15.0]]
        })
        .collect();
    Face {
        id,
        kind: "cylinder".to_string(),
        area: std::f64::consts::TAU * r * 15.0,
        normal: [0.0, 0.0, 1.0],
        origin: Some([x, y, 0.0]),
        axis: Some([0.0, 0.0, 1.0]),
        radius: Some(r),
        concave: Some(true),
        vertices,
        triangles: Vec::new(),
    }
}

fn run(holes: &[(f64, f64)], skip: &[usize]) -> Vec<Hit> {
    let mut faces = block();
    for (i, &(x, y)) in holes.iter().enumerate() {
        faces.push(hole(6 + i, x, y));
    }
    let brep = Brep {
        volume: 1.0,
        faces,
        edges: Vec::<Edge>::new(),
    };
    let mesh = Mesh::from_brep(&brep);
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    check(&r, &brep, &mesh, &Settings::default(), skip)
}

#[test]
fn a_hole_with_a_half_millimetre_web_to_the_side_is_costly() {
    let h = run(&[(3.5, 20.0)], &[]);
    assert_eq!(h.len(), 1, "{h:?}");
    let f = &h[0].finding;
    assert_eq!(f.rule_id, "MACH-HOLE-EDGE");
    assert_eq!(f.severity, Severity::Costly);
    assert!(
        f.what.contains("web of 0.50 mm to side face 0"),
        "{}",
        f.what
    );
    assert!(f.what.contains("D6.0"), "{}", f.what);
    assert_eq!(f.why.measured.as_deref(), Some("web 0.50 mm"));
    assert_eq!(h[0].faces, vec![6, 0]);
}

#[test]
fn a_hole_under_one_and_a_half_diameters_from_the_side_is_a_note() {
    let h = run(&[(7.0, 20.0)], &[]);
    assert_eq!(h.len(), 1, "{h:?}");
    let f = &h[0].finding;
    assert_eq!(f.severity, Severity::Note);
    assert!(
        f.what.contains("web of 4.00 mm to side face 0"),
        "{}",
        f.what
    );
    assert!(
        f.why
            .text
            .contains("strength rule for joints, not a cutting rule")
    );
    assert_eq!(
        f.why.measured.as_deref(),
        Some("centre 7.00 mm from the side (1.17 x D)")
    );
}

#[test]
fn a_hole_two_diameters_from_the_side_passes() {
    assert!(run(&[(12.0, 20.0)], &[]).is_empty());
}

#[test]
fn two_holes_with_a_web_under_the_minimum_wall_are_costly() {
    let h = run(&[(20.0, 20.0), (26.6, 20.0)], &[]);
    assert_eq!(h.len(), 1, "{h:?}");
    let f = &h[0].finding;
    assert_eq!(f.severity, Severity::Costly);
    assert!(f.what.contains("web of 0.60 mm between them"), "{}", f.what);
    assert_eq!(h[0].faces, vec![6, 7]);
}

#[test]
fn two_holes_three_diameters_apart_pass() {
    assert!(run(&[(20.0, 20.0), (38.0, 20.0)], &[]).is_empty());
}

#[test]
fn a_hole_that_breaks_out_of_the_side_is_left_out() {
    // The axis is 2 mm from the side: the D6 hole is open at the side (a notch).
    assert!(run(&[(2.0, 20.0)], &[]).is_empty());
}

#[test]
fn a_tube_of_mach_thin_cyl_wall_is_left_out() {
    assert!(run(&[(3.5, 20.0)], &[6]).is_empty());
}

#[test]
fn a_side_face_hidden_behind_another_face_is_not_measured() {
    // A face at x = 8.5, 0.5 mm from the hole's wall, but above its depth (z 20 to 30): the
    // rays from the hole wall do not meet it, so it is no side face of this hole.
    let mut faces = block();
    faces.push(plane(
        6,
        [-1.0, 0.0, 0.0],
        [
            [8.5, 0.0, 20.0],
            [8.5, 40.0, 20.0],
            [8.5, 40.0, 30.0],
            [8.5, 0.0, 30.0],
        ],
    ));
    faces.push(hole(7, 12.0, 20.0));
    let brep = Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    };
    let mesh = Mesh::from_brep(&brep);
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    assert!(check(&r, &brep, &mesh, &Settings::default(), &[]).is_empty());
}
