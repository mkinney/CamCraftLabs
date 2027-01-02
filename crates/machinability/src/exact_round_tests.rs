use super::*;
use crate::brep::Edge;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const Z: V = [0.0, 0.0, 1.0];

fn face(id: usize, kind: &str, radius: Option<f64>, concave: Option<bool>) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 0.0,
        normal: Z,
        origin: None,
        axis: None,
        radius,
        concave,
        vertices: Vec::new(),
        triangles: Vec::new(),
    }
}

/// The point of a torus round Z (its tube of radius `r`, `far` from the origin) at the turn `u` and
/// the angle `v` over the level of the middle of the tube, and the way out of the tube there.
fn on_torus(far: f64, r: f64, u: f64, v: f64) -> (V, V) {
    let out = [u.cos(), u.sin(), 0.0];
    let n = add(scale(out, v.cos()), scale(Z, v.sin()));
    (add(scale(out, far), scale(n, r)), n)
}

/// An edge of face 0 and `other`, over a curve that gives a point and a normal from 0 to 1.
fn edge(other: usize, inside: bool, at: impl Fn(f64) -> (V, V)) -> Edge {
    let n = scale(at(0.5).1, if inside { -1.0 } else { 1.0 });
    Edge {
        faces: vec![0, other],
        line: false,
        a: at(0.0).0,
        b: at(1.0).0,
        mid: at(0.5).0,
        normals: Some([n, n]),
    }
}

/// A piece of a torus from the turn 0 to `turn` and over the tube angles `v`, between walls that
/// are cylinders round Z. A piece all the way round has no edges at its seam, as from the reader.
fn piece(far: f64, r: f64, turn: f64, v: [f64; 2], inside: bool) -> Brep {
    let mut wall = face(1, "cylinder", Some(far + r), Some(false));
    wall.axis = Some(Z);
    let mut edges: Vec<Edge> = v
        .iter()
        .map(|v| edge(1, inside, |t| on_torus(far, r, t * turn, *v)))
        .collect();
    if turn < TAU - 1e-9 {
        for u in [0.0, turn] {
            let across = |t: f64| on_torus(far, r, u, v[0] + t * (v[1] - v[0]));
            edges.push(edge(2, inside, across));
        }
    }
    let faces = vec![
        face(0, "torus", Some(r), Some(inside)),
        wall,
        face(2, "torus", Some(r), Some(inside)),
    ];
    Brep {
        volume: 0.0,
        faces,
        edges,
    }
}

#[test]
fn a_torus_is_found_from_its_edges_in_one_piece_or_a_part() {
    let quarter = [0.0, FRAC_PI_2];
    for (what, turn, v) in [
        ("a ring", TAU, quarter),
        ("a half", PI, quarter),
        ("a corner of a box", FRAC_PI_2, quarter),
        ("the rim of a hole", TAU, [FRAC_PI_2, PI]),
        // Both edges of the round rim of a tube run into a wall: no normal has a part along Z.
        ("the rim of a tube", TAU, [0.0, PI]),
    ] {
        for inside in [false, true] {
            let b = piece(11.825, 3.175, turn, v, inside);
            let s = shape(&b, &b.faces[0]).unwrap_or_else(|| panic!("{what}: no torus"));
            assert!(len(s.centre) < 1e-6, "{what}: {s:?}");
            assert!(dot(s.axis, Z).abs() > 1.0 - 1e-9, "{what}: {s:?}");
            assert!((s.far - 11.825).abs() < 1e-6, "{what}: {s:?}");
            // The normal points out of the material: into the tube of an inside round.
            let (p, n) = on_torus(11.825, 3.175, 0.3 * turn, v[0] + 0.2);
            let got = s.normal(p).expect("normal");
            let want = if inside { -1.0 } else { 1.0 };
            assert!((dot(got, n) - want).abs() < 1e-9, "{what}: {got:?}");
            let r = radius(&b, &b.faces[0]).expect("radius");
            assert!((r - want * 3.175).abs() < 1e-12, "{what}: {r}");
        }
    }
}

/// A sphere of radius `r` whose edges are the circles or arcs `at`, from a direction to the next.
fn ball(r: f64, inside: bool, arcs: &[[V; 3]]) -> Brep {
    let edges = arcs.iter().map(|dirs| {
        edge(1, inside, |t| {
            let d = unit(dirs[(t * 2.0).round() as usize]);
            (scale(d, r), d)
        })
    });
    Brep {
        volume: 0.0,
        faces: vec![face(0, "sphere", None, None), face(1, "plane", None, None)],
        edges: edges.collect(),
    }
}

#[test]
fn a_sphere_is_told_its_own_radius() {
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let arc = |a: V, b: V| [a, add(a, b), b];
    let corner = [arc(x, y), arc(y, Z), arc(Z, x)];
    // A low dome: one circle, 60 degrees down from the pole, from a seam round to it.
    let low = |x: f64| [x * 60f64.to_radians().sin(), 0.0, 0.5];
    let dome = [[low(1.0), low(-1.0), low(1.0)]];
    for (inside, sign) in [(false, 1.0), (true, -1.0)] {
        for arcs in [&corner[..], &dome[..]] {
            let b = ball(3.175, inside, arcs);
            let r = radius(&b, &b.faces[0]).expect("radius");
            assert!((r - sign * 3.175).abs() < 1e-9, "{r}");
        }
    }
}

#[test]
fn without_the_facts_of_the_file_the_mesh_has_to_do() {
    // An older reader gives no radius of a torus, and no normals.
    let mut b = piece(20.0, 2.0, PI, [0.0, FRAC_PI_2], false);
    b.faces[0].radius = None;
    assert_eq!(radius(&b, &b.faces[0]), None);
    let mut b = piece(20.0, 2.0, PI, [0.0, FRAC_PI_2], false);
    for e in &mut b.edges {
        e.normals = None;
    }
    assert!(shape(&b, &b.faces[0]).is_none());
    assert_eq!(radius(&b, &b.faces[0]), Some(2.0), "the radius is enough");
    // An edge that is not on the surface: something else than a torus.
    let mut b = piece(20.0, 2.0, PI, [0.0, FRAC_PI_2], false);
    b.edges[0].a[0] += 0.05;
    assert!(shape(&b, &b.faces[0]).is_none());
    // A mesh that is somewhere else.
    let mut b = piece(20.0, 2.0, PI, [0.0, FRAC_PI_2], false);
    b.faces[0].vertices = vec![[0.0, 0.0, 5.0]];
    assert!(shape(&b, &b.faces[0]).is_none());
}

#[test]
fn a_leaning_facet_does_not_stop_the_tool_and_a_real_overhang_does() {
    let b = piece(11.825, 3.175, PI, [-FRAC_PI_2, FRAC_PI_2], false);
    let rounds = Rounds::new(&b);
    assert!(rounds.knows(0) && !rounds.knows(1));
    // A facet that leans over a ray to the top by 9 degrees, just over the widest level and just
    // under it. Only under it does the round itself lean over.
    let (sin, cos) = 9f64.to_radians().sin_cos();
    let leaning = Tri {
        a: [0.0; 3],
        b: [0.0; 3],
        c: [0.0; 3],
        n: [cos, 0.0, -sin],
        face: 0,
        area: 1.0,
    };
    let at = |v: f64| on_torus(11.825, 3.175, 0.0, v).0;
    let stops = |t: &Tri, v: f64| rounds.stop(0, sub(at(v), Z), Z, &[(1.0, t)]);
    assert!(!stops(&leaning, 0.05));
    assert!(stops(&leaning, -0.05));
    // A face that is not known stops the ray, whether it goes in or comes out there.
    let plane = Tri { face: 9, ..leaning };
    assert!(stops(&plane, 0.05));
    assert!(stops(&Tri { n: Z, ..plane }, 0.05));
}

#[test]
fn a_ray_comes_out_only_along_the_wall_that_its_round_runs_on_into() {
    // A bore of R10 (face 1) with a foot round of R1 (face 0), and the bore of R9 of a lip (face 2).
    // The top of the plate (face 3) ends at the first, the top of the lip (face 4) at the second.
    let shape = |far: f64, radius: f64| Shape {
        centre: Z,
        axis: Z,
        far,
        radius,
        straight: far == 0.0,
    };
    let rounds = Rounds {
        shapes: vec![
            Some(shape(9.0, -1.0)),
            Some(shape(0.0, -10.0)),
            Some(shape(0.0, -9.0)),
            None,
            None,
        ],
        slack: vec![0.05, 0.05, 0.05, 0.0, 0.0],
        chain: vec![0, 0, 2, 3, 4],
        ends: vec![vec![], vec![], vec![], vec![1], vec![2]],
    };
    let out = |face: usize| Tri {
        a: [0.0; 3],
        b: [0.0; 3],
        c: [0.0; 3],
        n: Z,
        face,
        area: 1.0,
    };
    // The ray runs up `x` from the axis, from a point of the foot round.
    let stops = |x: f64, face: usize| rounds.stop(0, [x, 0.0, 1.0], Z, &[(8.0, &out(face))]);
    assert!(!stops(10.03, 3), "in the chords of the open bore");
    assert!(!stops(10.03, 1), "out through the wall itself");
    assert!(stops(10.2, 3), "deeper than the chords");
    assert!(stops(10.03, 4), "through the lip");
    assert!(stops(9.03, 4), "at the edge of the lip");
    assert!(stops(9.03, 2), "out through the bore of the lip");
}

#[test]
fn a_ledge_on_a_wall_does_not_count_as_ending_at_it() {
    // A bore of R10 (face 0). The top of the plate (face 1) and that of a ledge in the bore (face 2)
    // both meet it.
    let mut wall = face(0, "cylinder", Some(10.0), Some(true));
    wall.origin = Some([0.0; 3]);
    wall.axis = Some(Z);
    let flat = |id: usize, to: f64| {
        let mut f = face(id, "plane", None, None);
        f.vertices = vec![[10.0, 0.0, 0.0], [to, 0.0, 0.0]];
        f
    };
    let rim = |other: usize| edge(other, true, |t| on_torus(0.0, 10.0, t * TAU, 0.0));
    let rounds = Rounds::new(&Brep {
        volume: 0.0,
        faces: vec![wall, flat(1, 20.0), flat(2, 8.0)],
        edges: vec![rim(1), rim(2)],
    });
    assert_eq!(rounds.ends, [vec![], vec![0], vec![]]);
    // The ray runs up along the wall, or through the ledge, and comes out at its top.
    let stops = |x: f64, face: usize| {
        let top = Tri {
            a: [0.0; 3],
            b: [0.0; 3],
            c: [0.0; 3],
            n: Z,
            face,
            area: 1.0,
        };
        rounds.stop(0, [x, 0.0, -1.0], Z, &[(1.0, &top)])
    };
    assert!(!stops(10.0005, 1), "at the wall, out at the top");
    assert!(stops(9.0, 2), "through the ledge");
}
