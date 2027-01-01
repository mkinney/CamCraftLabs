//! Unit tests of the two halves of one cone chamfer (CamCraftLabs#1651): the faces of one cone
//! split along a seam are one finding with the whole length of the cone, and two cones on one
//! axis, one at each end of a hole, keep their own findings. The parts here are bare faces and
//! edges: [`halves`] reads only the kind of a face and the edges between them.
//! Provenance: our own geometry.

use super::*;
use crate::brep::{Brep, Edge};

/// A bare face of the given kind, as [`halves`] sees it.
fn face(id: usize, kind: &str) -> crate::brep::Face {
    crate::brep::Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 0.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 2]],
    }
}

/// An edge between two faces: a seam of one cone when it is a line, or when the reader's exact
/// normals of the two faces agree along it.
fn seam(faces: [usize; 2], line: bool, normals: Option<[V; 2]>) -> Edge {
    let (a, b) = ([5.0, 0.0, 0.0], [5.0, 0.0, 3.0]);
    Edge {
        faces: faces.to_vec(),
        line,
        a,
        b,
        mid: [5.0, 0.0, 1.5],
        normals,
    }
}

/// One cone chamfer per entry: each half of the countersink of CamCraftLabs#1651 is 20.5 mm long.
fn half_chamfers() -> Vec<Chamfer> {
    let axis = Some([0.0, 0.0, 1.0]);
    vec![
        Chamfer {
            face: 0,
            width: 4.0,
            length: 20.5,
            axis,
        },
        Chamfer {
            face: 1,
            width: 4.0,
            length: 20.5,
            axis,
        },
    ]
}

#[test]
fn the_two_halves_of_one_cone_are_one_chamfer_of_the_whole_length() {
    // The seams of the two halves: straight generatrices, as a file without edge normals has.
    let b = Brep {
        volume: 0.0,
        faces: vec![face(0, "cone"), face(1, "cone")],
        edges: vec![seam([0, 1], true, None), seam([0, 1], true, None)],
    };
    let one = halves(&b, &half_chamfers());
    assert_eq!(one.len(), 1, "{one:?}");
    assert_eq!(one[0].faces, vec![0, 1]);
    assert!((one[0].length - 41.0).abs() < 1e-9, "{}", one[0].length);
    assert_eq!(one[0].axis, Some([0.0, 0.0, 1.0]));
}

#[test]
fn a_seam_with_the_normals_of_one_surface_joins_the_halves() {
    // A file with the reader's exact normals: the normals of the one cone agree along the seam.
    let n = [[-1.0, 0.0, 0.25], [-1.0, 0.0, 0.25]];
    let b = Brep {
        volume: 0.0,
        faces: vec![face(0, "cone"), face(1, "cone")],
        edges: vec![seam([0, 1], false, Some(n))],
    };
    let one = halves(&b, &half_chamfers());
    assert_eq!(one.len(), 1, "{one:?}");
    assert_eq!(one[0].faces, vec![0, 1]);
}

#[test]
fn a_step_between_two_cones_keeps_two_chamfers() {
    // The edge between the two faces is not a seam: its normals differ, and it is not a line.
    let b = Brep {
        volume: 0.0,
        faces: vec![face(0, "cone"), face(1, "cone")],
        edges: vec![seam(
            [3, 7],
            false,
            Some([[-1.0, 0.0, 0.25], [1.0, 0.0, 0.25]]),
        )],
    };
    let one = halves(&b, &half_chamfers());
    assert_eq!(one.len(), 2, "{one:?}");
    assert_eq!(one[0].faces, vec![0]);
    assert_eq!(one[1].faces, vec![1]);
}

#[test]
fn two_countersinks_on_one_axis_stay_two_chamfers() {
    // One at each end of a hole: the two cones share no edge, so neither joins the other.
    let b = Brep {
        volume: 0.0,
        faces: vec![face(0, "cone"), face(1, "cone")],
        edges: vec![],
    };
    let one = halves(&b, &half_chamfers());
    assert_eq!(one.len(), 2, "{one:?}");
    assert_eq!(one[0].faces, vec![0]);
    assert_eq!(one[1].faces, vec![1]);
}

#[test]
fn a_cone_beside_a_plane_is_no_halves() {
    // The smooth edge of a plane chamfer beside a cone joins nothing: only two cones do.
    let b = Brep {
        volume: 0.0,
        faces: vec![face(0, "cone"), face(1, "plane")],
        edges: vec![seam([0, 1], true, None)],
    };
    let cs = vec![
        Chamfer {
            face: 0,
            width: 4.0,
            length: 20.5,
            axis: Some([0.0, 0.0, 1.0]),
        },
        Chamfer {
            face: 1,
            width: 4.0,
            length: 20.5,
            axis: None,
        },
    ];
    let one = halves(&b, &cs);
    assert_eq!(one.len(), 2, "{one:?}");
}
