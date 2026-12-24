//! The edge verdict and the side of an edge from the exact normals (CamCraftLabs#1081), on the
//! meshes that the issue gives, on feather edges and on creases that the mesh leans over.
//! Provenance: our own test geometry.

use crate::edge_normals::{is_concave_edge, is_sharp_edge};
use crate::tangent_round_tests::face;
use crate::topo::{is_concave, is_sharp};
use machinability::brep::{Edge, Face};
use machinability::geom::{V, unit};

const UP: V = [0.0, 0.0, 1.0];

/// The edge along y through the origin, with the given normals or none.
fn edge(normals: Option<[V; 2]>) -> Edge {
    Edge {
        faces: vec![0, 1],
        line: true,
        a: [0.0, -5.0, 0.0],
        b: [0.0, 5.0, 0.0],
        mid: [0.0; 3],
        normals,
    }
}

/// A top face across y from -5 to 5 through `rows` rows 1 mm apart from x = 0, out along
/// `side` (-1 or 1), with the height `z(u)` at u = |x|.
fn top(id: usize, side: f64, rows: usize, z: impl Fn(f64) -> f64) -> Face {
    let mut vertices = Vec::new();
    for k in 0..rows {
        let u = k as f64;
        for y in [-5.0, 0.0, 5.0] {
            vertices.push([side * u, y, z(u)]);
        }
    }
    let tris = (0..rows - 1)
        .flat_map(|k| (0..2).map(move |j| (k * 3 + j, (k + 1) * 3 + j)))
        .flat_map(|(a, b)| [[a, a + 1, b + 1], [a, b + 1, b]])
        .collect();
    face(id, "other", vertices, tris, |_| UP)
}

/// The flat top z = 0 from x = -8 to the edge.
fn flat() -> Face {
    let points = vec![
        [-8.0, -5.0, 0.0],
        [0.0, -5.0, 0.0],
        [0.0, 5.0, 0.0],
        [-8.0, 5.0, 0.0],
    ];
    face(0, "plane", points, vec![[0, 1, 2], [0, 2, 3]], |_| UP)
}

/// Items 1 to 3 of the issue with the rows that it gives: the mesh fit reads each one wrong, and
/// the exact normals read each one right, in both orders.
#[test]
fn the_normals_settle_the_meshes_that_the_fit_reads_wrong() {
    let cases = [
        (
            "item 1: a crease of 2.29 degrees",
            top(0, -1.0, 5, |u| -0.03 * u * u - 0.03 * u.powi(3)),
            top(1, 1.0, 5, |u| -0.04 * u + 0.03 * u * u + 0.03 * u.powi(3)),
            unit([0.04, 0.0, 1.0]),
            true,
        ),
        (
            "item 2: tangent, five and four rows",
            top(0, -1.0, 5, |u| 0.03 * u * u + 0.02 * u.powi(3)),
            top(1, 1.0, 4, |u| -0.1 * u * u - 0.02 * u.powi(3)),
            UP,
            false,
        ),
        (
            "item 3: a flat into a fourth-order face",
            flat(),
            top(1, 1.0, 4, |u| {
                -0.08 * u * u + 0.022 * u.powi(3) - 0.005 * u.powi(4)
            }),
            UP,
            false,
        ),
    ];
    for (name, a, b, nb, sharp) in cases {
        assert_eq!(is_sharp(&a, &b, [0.0; 3]), !sharp, "{name}: the fit");
        let e = edge(Some([UP, nb]));
        assert_eq!(is_sharp_edge(&e, &a, &b), sharp, "{name}");
        assert_eq!(is_sharp_edge(&e, &b, &a), sharp, "{name}, turned round");
    }
}

/// A feather edge: the two normals are opposite, or nearly, and their cross product is as small
/// as that of tangent faces. It is sharp.
#[test]
fn opposite_normals_are_a_sharp_edge() {
    let (a, b) = (flat(), top(1, 1.0, 2, |_| 0.0));
    for deg in [0.0_f64, 0.3, 0.57, 1.1, 5.0] {
        let (s, c) = deg.to_radians().sin_cos();
        let e = edge(Some([[0.0, 0.0, -1.0], [s, 0.0, c]]));
        assert!(is_sharp_edge(&e, &a, &b), "{deg} degrees");
        assert!(is_sharp_edge(&e, &b, &a), "{deg} degrees, turned round");
    }
}

/// The side of a crease comes from the exact normals, also where the mesh leans the other way:
/// one row of a face that leaves the edge downward and then bends up (and the reverse).
#[test]
fn the_side_of_a_crease_does_not_depend_on_the_lean_of_the_mesh() {
    for (slope, bend) in [(-0.03, 0.1), (0.03, -0.1), (-0.03, -0.1), (0.03, 0.1)] {
        let (a, b) = (flat(), top(1, 1.0, 2, |u| slope * u + bend * u * u));
        let e = edge(Some([UP, unit([-slope, 0.0, 1.0])]));
        let inside = slope > 0.0;
        assert!(is_sharp_edge(&e, &a, &b));
        assert_eq!(is_concave_edge(&e, &a, &b), inside, "{slope} {bend}");
        assert_eq!(is_concave_edge(&e, &b, &a), inside, "{slope} {bend} turned");
        // The mesh alone follows its row; without the normals it still decides.
        let row = slope + bend > 0.0;
        assert_eq!(is_concave(&a, &b, e.mid), row, "{slope} {bend} mesh");
        assert_eq!(is_concave_edge(&edge(None), &a, &b), row);
    }
}

/// A square corner is inside or outside by the normals as by the mesh, whichever face is asked
/// for first.
#[test]
fn a_square_corner_is_inside_or_outside_as_by_the_mesh() {
    for up in [true, false] {
        let h = if up { 4.0 } else { -4.0 };
        let points = vec![
            [0.0, -5.0, 0.0],
            [0.0, 5.0, 0.0],
            [0.0, 5.0, h],
            [0.0, -5.0, h],
        ];
        // The material is under the flat: a wall up from it looks back over it, one down looks out.
        let out = [if up { -1.0 } else { 1.0 }, 0.0, 0.0];
        let wall = face(1, "plane", points, vec![[0, 1, 2], [0, 2, 3]], |_| out);
        let e = edge(Some([UP, out]));
        let flat = flat();
        for (a, b) in [(&flat, &wall), (&wall, &flat)] {
            assert!(is_sharp_edge(&e, a, b));
            assert_eq!(is_concave_edge(&e, a, b), up);
            assert_eq!(is_concave(a, b, e.mid), up);
        }
    }
}
