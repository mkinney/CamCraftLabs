//! The edge verdict from the readers' exact surface normals (CamCraftLabs#1081): the three
//! reproductions of the issue, in both face orders, the fallback for a file without normals, and
//! the soundness gate on the normals. Provenance: our own test geometry; the normals are the
//! exact ones of the reproductions' polynomials at the edge.

use crate::edge_normals::is_sharp_edge;
use crate::tangent_round_tests::{bottom_and_rows, face};
use crate::topo::is_sharp;
use machinability::brep::{Edge, Face};
use machinability::geom::{V, scale, unit};

/// A bottom (z = 0 for x <= 0, normal down) and a face across it at the origin edge, as the
/// reproductions of CamCraftLabs#1081 have them; the verdict comes from the edge's normals.
fn faces() -> (Face, Face) {
    let bottom = face(
        0,
        "plane",
        vec![
            [-20.0, -5.0, 0.0],
            [0.0, -5.0, 0.0],
            [0.0, 5.0, 0.0],
            [-20.0, 5.0, 0.0],
        ],
        vec![[0, 1, 2], [0, 2, 3]],
        |_| [0.0, 0.0, -1.0],
    );
    let other = face(
        1,
        "other",
        vec![
            [0.0, -5.0, 0.0],
            [4.0, -5.0, 0.0],
            [4.0, 5.0, 0.0],
            [0.0, 5.0, 0.0],
        ],
        vec![[0, 1, 2], [0, 2, 3]],
        |_| [0.0, 0.0, 1.0],
    );
    (bottom, other)
}

/// The origin edge of those faces, with the given normals (in `faces` order) or none.
fn edge(normals: Option<[V; 2]>) -> Edge {
    Edge {
        faces: vec![0, 1],
        line: true,
        a: [0.0, -5.0, 0.0],
        b: [0.0, 5.0, 0.0],
        mid: [0.0, 0.0, 0.0],
        normals,
    }
}

/// CamCraftLabs#1081 item 1: the crease of 2.29 degrees between the two freeform faces. The left
/// face z = -0.03u^2 - 0.03u^3 is flat at the edge (normal up); the right z = -0.04u + 0.03u^2 +
/// 0.03u^3 leans by its slope -0.04, so its normal is unit([0.04, 0, 1]). The exact normals give
/// the crease in both orders; the fit of the PR head read it as tangent.
#[test]
fn the_crease_of_the_exact_normals_is_sharp_in_both_orders() {
    let up = [0.0, 0.0, 1.0];
    let leaning = unit([0.04, 0.0, 1.0]);
    let (a, b) = faces();
    let e = edge(Some([up, leaning]));
    assert!(is_sharp_edge(&e, &a, &b));
    let e = edge(Some([leaning, up]));
    assert!(is_sharp_edge(&e, &a, &b));
}

/// CamCraftLabs#1081 items 2 and 3: the tangent faces (both flat at the edge, whatever their row
/// counts and orders) read as tangent: no false corner from the exact normals.
#[test]
fn the_tangent_faces_of_the_exact_normals_are_not_sharp() {
    let up = [0.0, 0.0, 1.0];
    let (a, b) = faces();
    let e = edge(Some([up, up]));
    assert!(!is_sharp_edge(&e, &a, &b));
    assert!(!is_sharp_edge(&e, &b, &a));
}

/// The verdict does not depend on which face is named first: the normals travel with the faces.
#[test]
fn the_verdict_is_the_same_in_either_face_order() {
    let up = [0.0, 0.0, 1.0];
    let leaning = unit([0.04, 0.0, 1.0]);
    let (a, b) = faces();
    let one = edge(Some([up, leaning]));
    let other = edge(Some([leaning, up]));
    assert_eq!(is_sharp_edge(&one, &a, &b), is_sharp_edge(&other, &a, &b));
    assert_eq!(is_sharp_edge(&one, &b, &a), is_sharp_edge(&other, &b, &a));
}

/// A file may write the normals of any length: the direction is what settles the edge.
#[test]
fn the_length_of_the_normals_does_not_move_the_verdict() {
    let leaning = unit([0.04, 0.0, 1.0]);
    let (a, b) = faces();
    let scaled = edge(Some([scale([0.0, 0.0, 1.0], 3.0), scale(leaning, 0.7)]));
    assert!(is_sharp_edge(&scaled, &a, &b));
    let up = edge(Some([
        scale([0.0, 0.0, 1.0], 0.6),
        scale([0.0, 0.0, 1.0], 9.0),
    ]));
    assert!(!is_sharp_edge(&up, &a, &b));
}

/// A file without the normals (a stored `.brep.json`, an older reader) falls back to the mesh fit
/// of [`is_sharp`]: a crease the fit finds stays, a tangent the fit leaves stays.
#[test]
fn a_file_without_normals_falls_back_to_the_mesh_fit() {
    // A rounding of R5 with rows at 3, 6 and 9 degrees: an outside crease of 3 degrees.
    let (bottom, round) = bottom_and_rows(5.0, &[3.0, 6.0, 9.0]);
    let creased = edge(None);
    assert!(is_sharp(&bottom, &round, creased.mid));
    assert!(is_sharp_edge(&creased, &bottom, &round));
    // The same rounding tangent at the edge (the first row at 0 degrees).
    let (bottom, round) = bottom_and_rows(5.0, &[0.0, 3.0, 6.0]);
    let tangent = edge(None);
    assert!(!is_sharp(&bottom, &round, tangent.mid));
    assert!(!is_sharp_edge(&tangent, &bottom, &round));
}

/// Normals that are not sound (a zero, a NaN, a vector too short to be a direction) do not
/// settle the edge: the verdict falls back to the mesh fit, as for a file without them.
#[test]
fn unsound_normals_fall_back_to_the_mesh_fit() {
    let (bottom, round) = bottom_and_rows(5.0, &[3.0, 6.0, 9.0]);
    let mid = [0.0, 0.0, 0.0];
    let nan: V = [f64::NAN, 0.0, 0.0];
    for normals in [
        [[0.0, 0.0, 0.0], [0.04, 0.0, 1.0]],
        [nan, [0.04, 0.0, 1.0]],
        [[0.3, 0.0, 0.0], [0.04, 0.0, 1.0]],
    ] {
        let e = edge(Some(normals));
        assert_eq!(
            is_sharp_edge(&e, &bottom, &round),
            is_sharp(&bottom, &round, mid),
            "normals {normals:?}"
        );
    }
}
