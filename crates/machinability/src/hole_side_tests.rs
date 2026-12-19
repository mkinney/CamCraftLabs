//! Unit tests of the side-face part of MACH-HOLE-EDGE (CamCraftLabs#612): a web that is thin over
//! only a part of the hole depth. The block and the holes are those of `hole_edge_tests.rs`.
use super::*;

/// A side face with normal -x at `x`, over the whole width of the block, from `z0` to `z1`.
fn side_x(id: usize, x: f64, z0: f64, z1: f64) -> Face {
    plane(
        id,
        [-1.0, 0.0, 0.0],
        [[x, 0.0, z0], [x, 40.0, z0], [x, 40.0, z1], [x, 0.0, z1]],
    )
}

/// A level face at height `z` from x = -10 to x = 0, with normal `nz`: a side of a lip.
fn step_z(id: usize, z: f64, nz: f64) -> Face {
    plane(
        id,
        [0.0, 0.0, nz],
        [
            [-10.0, 0.0, z],
            [0.0, 0.0, z],
            [0.0, 40.0, z],
            [-10.0, 40.0, z],
        ],
    )
}

/// The block with its side at x = -10, but at x = 0 from `z0` to `z1` (face 0).
fn stepped(z0: f64, z1: f64) -> Vec<Face> {
    let mut faces = block();
    faces[0] = side_x(0, 0.0, z0, z1);
    if z0 > 0.0 {
        faces.push(side_x(faces.len(), -10.0, 0.0, z0));
        faces.push(step_z(faces.len(), z0, 1.0));
    }
    if z1 < 15.0 {
        faces.push(side_x(faces.len(), -10.0, z1, 15.0));
        faces.push(step_z(faces.len(), z1, -1.0));
    }
    faces
}

#[test]
fn a_web_that_is_thin_over_a_part_of_the_depth_is_costly() {
    // The first case is the probe of the review of CamCraftLabs#629: the first millimetre.
    for (z0, z1) in [
        (0.0, 1.0),
        (14.9, 15.0),
        (5.0, 5.2),
        (0.0, 0.01),
        (2.0, 13.0),
    ] {
        let h = run_faces(stepped(z0, z1), &[(3.5, 20.0)]);
        assert_eq!(h.len(), 1, "z {z0} to {z1}: {h:?}");
        let f = &h[0].finding;
        assert_eq!(f.severity, Severity::Costly);
        assert!(
            f.what.contains("web of 0.50 mm to side face 0"),
            "{}",
            f.what
        );
    }
}

#[test]
fn a_step_away_from_the_hole_gives_no_finding() {
    let h = run_faces(stepped(0.0, 1.0), &[(12.0, 20.0)]);
    assert!(h.is_empty(), "{h:?}");
}

#[test]
fn a_face_behind_another_one_over_the_whole_depth_is_not_measured() {
    // A slot between the hole and the side, x = 5 to 8, over the whole depth: the web to the slot
    // wall at x = 8 is 1.5 mm. The side x = 0 is behind it.
    let mut faces = block();
    faces.push(side_x(6, 8.0, 0.0, 15.0));
    faces.push(plane(
        7,
        [1.0, 0.0, 0.0],
        [
            [5.0, 0.0, 0.0],
            [5.0, 40.0, 0.0],
            [5.0, 40.0, 15.0],
            [5.0, 0.0, 15.0],
        ],
    ));
    let h = run_faces(faces, &[(12.5, 20.0)]);
    assert_eq!(h.len(), 1, "{h:?}");
    let what = &h[0].finding.what;
    assert!(what.contains("web of 1.50 mm to side face 6"), "{what}");
}

#[test]
fn a_leaning_side_face_is_measured_where_it_is_nearest() {
    // The side leans from x = 0.2 at the bottom to x = 0 at the top (0.76 degrees): the web of the
    // hole is 0.30 mm at the bottom and 0.50 mm at the top.
    let l = (15.0_f64 * 15.0 + 0.2 * 0.2).sqrt();
    let mut faces = block();
    faces[0] = plane(
        0,
        [-15.0 / l, 0.0, -0.2 / l],
        [
            [0.2, 0.0, 0.0],
            [0.2, 40.0, 0.0],
            [0.0, 40.0, 15.0],
            [0.0, 0.0, 15.0],
        ],
    );
    let h = run_faces(faces, &[(3.5, 20.0)]);
    assert_eq!(h.len(), 1, "{h:?}");
    let what = &h[0].finding.what;
    assert!(what.contains("web of 0.30 mm to side face 0"), "{what}");
}
