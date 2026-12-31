//! Unit tests of MACH-HOLE-EDGE (CamCraftLabs#612): the examples of the issue, a block
//! 60 x 40 x 15 with D6 through holes.
use super::*;
use crate::brep::{Edge, Face};
use crate::geom::V;
use crate::rules::rules;
use std::f64::consts::{PI, TAU};

#[path = "hole_side_tests.rs"]
mod side;

fn plane(id: usize, normal: V, vertices: [V; 4]) -> Face {
    Face {
        tolerance: 0.0,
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

/// The wall of a D6 through hole along Z at (x, y) from angle `from` to `to` (0 is +x), as one
/// concave cylinder face.
fn wall(id: usize, x: f64, y: f64, from: f64, to: f64) -> Face {
    let (r, n) = (3.0, 32);
    let vertices: Vec<V> = (0..=n)
        .flat_map(|i| {
            let a = from + (to - from) * i as f64 / n as f64;
            let (px, py) = (x + r * a.cos(), y + r * a.sin());
            [[px, py, 0.0], [px, py, 15.0]]
        })
        .collect();
    Face {
        tolerance: 0.0,
        id,
        kind: "cylinder".to_string(),
        area: (to - from) * r * 15.0,
        normal: [0.0, 0.0, 1.0],
        origin: Some([x, y, 0.0]),
        axis: Some([0.0, 0.0, 1.0]),
        radius: Some(r),
        concave: Some(true),
        vertices,
        triangles: (0..n)
            .flat_map(|i| {
                let k = 2 * i;
                [[k, k + 1, k + 2], [k + 1, k + 3, k + 2]]
            })
            .collect(),
    }
}

/// A whole D6 hole.
fn hole(id: usize, x: f64, y: f64) -> Face {
    wall(id, x, y, 0.0, TAU)
}

/// A D6 hole that the side face x = 0 cuts open, its axis `x` mm from that face: a notch.
fn notch(id: usize, x: f64, y: f64) -> Face {
    let open = (x / 3.0).acos();
    wall(id, x, y, open - PI, PI - open)
}

fn run(holes: &[(f64, f64)], tubes: &[Vec<usize>]) -> Vec<Hit> {
    run_tubes(block(), holes, tubes)
}

fn run_tubes(mut faces: Vec<Face>, holes: &[(f64, f64)], tubes: &[Vec<usize>]) -> Vec<Hit> {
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
    check(&r, (&brep, &mesh), &Settings::default(), (tubes, &[]), &[]).hits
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
    check(&r, (&brep, &mesh), &Settings::default(), (&[], &[]), &[]).hits
}

/// A triangular face in the plane x = 18 (normal -x) with the given (y, z) corners.
fn tri_x18(id: usize, p: [(f64, f64); 3]) -> Face {
    Face {
        tolerance: 0.0,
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
    // Its corner at the top of the hole (y = 15) is 5.39 mm from the axis: that is a note.
    let h = run_with(vec![far], &[(20.0, 20.0), (26.6, 20.0)]);
    assert_eq!(h.len(), 2, "{h:?}");
    assert_eq!(h[0].finding.severity, Severity::Note);
    assert!(h[0].finding.what.contains("web of 2.39 mm to side face 6"));
    assert!(has_pair(&h), "{h:?}");
}

/// The walls of a pocket x < 18, y < 17.65 (faces 6 and 7). Both planes pass through a D6 hole at
/// (20, 20), but the pocket corner ends 0.086 mm before the hole wall: the hole is closed.
fn pocket() -> [Face; 2] {
    let (x, y, z) = (18.0, 17.65, 15.0);
    [
        plane(
            6,
            [-1.0, 0.0, 0.0],
            [[x, 0.0, 0.0], [x, y, 0.0], [x, y, z], [x, 0.0, z]],
        ),
        plane(
            7,
            [0.0, -1.0, 0.0],
            [[0.0, y, 0.0], [x, y, 0.0], [x, y, z], [0.0, y, z]],
        ),
    ]
}

fn has_pair(h: &[Hit]) -> bool {
    h.iter().any(|x| {
        x.finding.severity == Severity::Costly
            && x.finding.what.contains("web of 0.60 mm between them")
    })
}

#[test]
fn a_closed_hole_just_past_a_pocket_corner_keeps_its_pair() {
    let [side, end] = pocket();
    let end_only = Face {
        tolerance: 0.0,
        id: 6,
        ..end.clone()
    };
    for extra in [vec![side.clone()], vec![end_only], vec![side, end]] {
        let h = run_with(extra, &[(20.0, 20.0), (26.6, 20.0)]);
        assert!(has_pair(&h), "{h:?}");
    }
}

#[test]
fn the_seam_of_two_half_cylinders_is_no_opening() {
    // The halves meet at -x and +x, so one seam points at the pocket wall x = 18.
    let mut faces = block();
    faces.extend(pocket());
    faces.push(wall(8, 20.0, 20.0, 0.0, PI));
    faces.push(wall(9, 20.0, 20.0, PI, TAU));
    let h = run_faces(faces, &[(26.6, 20.0)]);
    assert!(has_pair(&h), "{h:?}");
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

#[test]
fn a_notch_gives_no_finding_and_no_pair_with_its_neighbour() {
    // The side face borders the cut and never overlaps it; the model error is 0 to 1e-2 mm. The
    // notch arc is 308 degrees (axis 2.7 mm from the side) and 330 degrees (2.9 mm): is_hole()
    // takes both as holes, so only the breakout test leaves them out.
    for x in [2.7, 2.9] {
        let half = (9.0_f64 - x * x).sqrt();
        for slack in [0.0, 1e-5, 1e-3, 1e-2] {
            let mut faces = block_with_open_side(half, slack);
            faces.push(notch(7, x, 20.0));
            let alone = run_faces(faces.clone(), &[]);
            assert!(alone.is_empty(), "x {x} slack {slack}: {alone:?}");
            let h = run_faces(faces, &[(x + 6.6, 20.0)]);
            assert!(
                h.iter().all(|x| !x.finding.what.contains("between them")),
                "x {x} slack {slack}: {h:?}"
            );
        }
    }
}

#[test]
fn a_wall_that_mach_thin_cyl_wall_tells_is_not_told_twice() {
    // A round outside of R3.5 about the hole D6: that finding tells 0.50, as far as the flat side is.
    let round = |at: f64| {
        let mut f = wall(6, at, 20.0, 0.0, TAU);
        (f.radius, f.concave) = (Some(3.5), Some(false));
        let mut faces = block();
        faces.push(f);
        run_tubes(faces, &[(3.5, 20.0)], &[vec![7, 6]])
    };
    assert!(round(3.5).is_empty());
    // A round outside off the middle tells a middle value: the thin wall is still told.
    assert_eq!(round(4.5).len(), 1);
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
    let found = check(&r, (&brep, &mesh), &Settings::default(), (&[], &[]), &[]);
    assert!(found.hits.is_empty() && found.not_measured.is_empty());
}
