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

fn run_with(extra: Vec<Face>, holes: &[(f64, f64)]) -> Vec<Hit> {
    let mut faces = block();
    faces.extend(extra);
    run_faces(faces, holes)
}

fn run_faces(mut faces: Vec<Face>, holes: &[(f64, f64)]) -> Vec<Hit> {
    let first = faces.len();
    for (i, &(x, y)) in holes.iter().enumerate() {
        faces.push(hole(first + i, x, y));
    }
    let brep = Brep {
        volume: 1.0,
        faces,
        edges: Vec::<Edge>::new(),
    };
    let mesh = Mesh::from_brep(&brep);
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    check(&r, &brep, &mesh, &Settings::default(), &[])
}

/// A triangular face in the plane x = 18 (normal -x) with the given (y, z) corners.
fn tri_x18(id: usize, p: [(f64, f64); 3]) -> Face {
    Face {
        id,
        kind: "plane".to_string(),
        area: 1.0,
        normal: [-1.0, 0.0, 0.0],
        origin: Some([18.0, p[0].0, p[0].1]),
        axis: None,
        radius: None,
        concave: None,
        vertices: p.iter().map(|&(y, z)| [18.0, y, z]).collect(),
        triangles: vec![[0, 1, 2]],
    }
}

#[test]
fn a_far_slanted_face_in_the_plane_does_not_hide_a_closed_hole_pair() {
    // Plane x = 18 passes through the cylinder at (20, 20), but this triangle lies at z >= y:
    // it cannot touch the hole (y 17 to 23, z 0 to 15). Its bounding intervals do overlap.
    let far = tri_x18(6, [(0.0, 0.0), (40.0, 40.0), (40.0, 60.0)]);
    let h = run_with(vec![far], &[(20.0, 20.0), (26.6, 20.0)]);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].finding.what.contains("web of 0.60 mm between them"));
}

#[test]
fn a_face_that_touches_the_hole_makes_it_a_notch() {
    // The same plane, a triangle that covers the hole's strip (y 17 to 23, z 0 to 15).
    let near = tri_x18(6, [(10.0, 0.0), (30.0, 0.0), (20.0, 15.0)]);
    let h = run_with(vec![near], &[(20.0, 20.0), (26.6, 20.0)]);
    assert!(
        h.iter().all(|x| !x.finding.what.contains("between them")),
        "{h:?}"
    );
}

#[test]
fn a_notch_makes_no_pair_with_its_neighbour() {
    // The notch at x = 2 is left out, so the hole at x = 8.5 has no pair finding with it.
    let h = run(&[(2.0, 20.0), (8.5, 20.0)], &[]);
    assert!(
        h.iter().all(|x| !x.finding.what.contains("between them")),
        "{h:?}"
    );
}

/// The block with the side face x = 0 as the real B-rep has it after a D6 notch at y = 20:
/// two rectangles with the opening `|y - 20| < half + slack` between them.
fn block_with_open_side(half: f64, slack: f64) -> Vec<Face> {
    let mut faces = block();
    let (lo, hi) = (20.0 - half - slack, 20.0 + half + slack);
    let rect = |id, y0, y1| {
        plane(
            id,
            [-1.0, 0.0, 0.0],
            [
                [0.0, y0, 0.0],
                [0.0, y1, 0.0],
                [0.0, y1, 15.0],
                [0.0, y0, 15.0],
            ],
        )
    };
    faces[0] = rect(0, 0.0, lo);
    faces.push(rect(6, hi, 40.0));
    faces
}

/// A D6 hole along Z whose cylinder face is trimmed to the part (x >= 0): an arc, not a circle.
fn trimmed_hole(id: usize, x: f64, y: f64) -> Face {
    let mut f = hole(id, x, y);
    f.vertices = (0..=64)
        .flat_map(|i| {
            let a = std::f64::consts::PI * (-1.0 + 2.0 * i as f64 / 64.0);
            [
                [x + 3.0 * a.cos(), y + 3.0 * a.sin(), 0.0],
                [x + 3.0 * a.cos(), y + 3.0 * a.sin(), 15.0],
            ]
        })
        .filter(|v| v[0] >= 0.0)
        .collect();
    f
}

#[test]
fn a_notch_with_a_real_opening_in_its_side_face_makes_no_pair() {
    // The side face borders the cut and never overlaps it; the model error is 0 to 1e-3 mm.
    let half = 5.0_f64.sqrt();
    for slack in [0.0, 1e-5, 1e-3, 1e-2] {
        let h = run_faces(
            block_with_open_side(half, slack),
            &[(2.0, 20.0), (8.5, 20.0)],
        );
        assert!(
            h.iter().all(|x| !x.finding.what.contains("between them")),
            "slack {slack}: {h:?}"
        );
    }
}

#[test]
fn a_trimmed_notch_at_2_9_mm_makes_no_pair_with_a_hole_at_9_5_mm() {
    // The notch arc is 330.3 degrees; the opening of the side face is sqrt(9 - 2.9^2) wide.
    let half = (9.0_f64 - 2.9 * 2.9).sqrt();
    for slack in [0.0, 1e-3] {
        let mut faces = block_with_open_side(half, slack);
        faces.push(trimmed_hole(7, 2.9, 20.0));
        faces.push(hole(8, 9.5, 20.0));
        let brep = Brep {
            volume: 1.0,
            faces,
            edges: Vec::<Edge>::new(),
        };
        let mesh = Mesh::from_brep(&brep);
        let r = rules().unwrap_or_else(|e| panic!("{e}"));
        let h = check(&r, &brep, &mesh, &Settings::default(), &[]);
        assert!(
            h.iter().all(|x| !x.finding.what.contains("between them")),
            "slack {slack}: {h:?}"
        );
    }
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
