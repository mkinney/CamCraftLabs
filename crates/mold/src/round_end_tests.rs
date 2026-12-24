//! Tests of the exact round of a rounded end, on faces of our own (CamCraftLabs#1169).

use super::*;

const UP: V = [0.0, 0.0, 1.0];
const OUT: V = [1.0, 0.0, 0.0];

fn face(id: usize, kind: &str, radius: f64, vertices: Vec<V>) -> Face {
    Face {
        id,
        kind: kind.into(),
        area: 1.0,
        normal: OUT,
        origin: (kind == "cylinder").then_some([0.0; 3]),
        axis: (kind == "cylinder").then_some(UP),
        radius: Some(radius),
        concave: Some(false),
        tolerance: 0.0,
        vertices,
        triangles: vec![],
    }
}

/// A cylinder of radius 10 up to z = 5 and a rounding of radius 2 on it, touching at z = 5.
fn part() -> Brep {
    let rim = [[10.0, 0.0, 5.0], [0.0, 10.0, 5.0], [-10.0, 0.0, 5.0]];
    let with = |more: V| rim.iter().copied().chain([more]).collect::<Vec<V>>();
    Brep {
        volume: 1.0,
        faces: vec![
            face(0, "cylinder", 10.0, with([10.0, 0.0, -5.0])),
            face(1, "torus", 2.0, with([8.0, 0.0, 7.0])),
        ],
        edges: vec![Edge {
            faces: vec![0, 1],
            line: false,
            a: rim[0],
            b: rim[0],
            mid: rim[2],
            normals: Some([[-1.0, 0.0, 0.0]; 2]),
        }],
    }
}

fn known(b: &Brep) -> bool {
    let all = rounds(b);
    assert!(all[0].is_none(), "the cylinder is no round");
    all[1].is_some()
}

#[test]
fn a_tangent_round_gives_its_exact_normals() {
    let all = rounds(&part());
    let round = all[1].expect("a tangent round");
    let k = std::f64::consts::FRAC_1_SQRT_2;
    let at = |p: V| round.normal(p).expect("a normal");
    for (p, n) in [
        ([10.0, 0.0, 5.0], OUT),
        ([8.0, 0.0, 7.0], UP),
        ([0.0, 8.0 + 2.0 * k, 5.0 + 2.0 * k], [0.0, k, k]),
        // A point on a chord of the rim, inside the round.
        ([9.95, 0.0, 5.0], OUT),
    ] {
        assert!(len(sub(at(p), n)) < 1e-9, "{p:?}: {:?}", at(p));
    }
    assert!(round.normal([0.0, 0.0, 5.0]).is_none());
    assert!(round.normal([8.0, 0.0, 5.0]).is_none());
}

#[test]
fn the_order_of_the_faces_of_an_edge_does_not_matter() {
    let mut b = part();
    b.edges[0].faces = vec![1, 0];
    assert!(known(&b));
}

#[test]
fn a_bead_that_meets_the_cylinder_at_an_angle_is_no_tangent_round() {
    let mut b = part();
    for lean in [-0.4, -0.01, 0.01, 0.4] {
        b.edges[0].normals = Some([[-1.0, 0.0, 0.0], unit([-1.0, 0.0, lean])]);
        assert!(!known(&b), "lean {lean}");
    }
}

#[test]
fn a_round_without_exact_normals_is_not_known() {
    let mut b = part();
    b.edges[0].normals = None;
    assert!(!known(&b));
}

#[test]
fn only_a_convex_round_on_an_outside_cylinder_is_known() {
    for id in [0, 1] {
        for concave in [Some(true), None] {
            let mut b = part();
            b.faces[id].concave = concave;
            assert!(!known(&b), "face {id} {concave:?}");
        }
    }
    // A hole's wall: the normals point to the axis.
    let mut b = part();
    b.edges[0].normals = Some([OUT; 2]);
    assert!(!known(&b));
}

#[test]
fn a_touching_line_that_is_no_circle_round_the_axis_is_not_known() {
    // A point that both faces share lies at another height.
    let mut b = part();
    for f in &mut b.faces {
        f.vertices.push([0.0, -10.0, 5.5]);
    }
    assert!(!known(&b));
    // The bend of a pipe: the tube is as wide as the cylinder.
    let mut b = part();
    b.faces[1].radius = Some(10.0);
    assert!(!known(&b));
}
