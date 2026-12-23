use super::*;
use crate::brep::Face;
use std::f64::consts::{FRAC_PI_2, PI};

/// A grid mesh of `f(u, v)` over [0, 1] x [0, 1], `n` steps each way, triangles turned so that
/// their normals point along `out(u, v)`.
fn grid(n: usize, f: impl Fn(f64, f64) -> V, out: impl Fn(f64, f64) -> V, kind: &str) -> Face {
    let mut vertices = Vec::new();
    for i in 0..=n {
        for j in 0..=n {
            vertices.push(f(i as f64 / n as f64, j as f64 / n as f64));
        }
    }
    let id = |i: usize, j: usize| i * (n + 1) + j;
    let mut triangles = Vec::new();
    for i in 0..n {
        for j in 0..n {
            for t in [
                [id(i, j), id(i + 1, j), id(i + 1, j + 1)],
                [id(i, j), id(i + 1, j + 1), id(i, j + 1)],
            ] {
                let (a, b, c) = (vertices[t[0]], vertices[t[1]], vertices[t[2]]);
                let normal = cross(sub(b, a), sub(c, a));
                let (u, v) = ((i as f64 + 0.5) / n as f64, (j as f64 + 0.5) / n as f64);
                let o = out(u, v);
                triangles.push(if dot(normal, o) >= 0.0 {
                    t
                } else {
                    [t[0], t[2], t[1]]
                });
            }
        }
    }
    Face {
        tolerance: 0.0,
        id: 0,
        kind: kind.into(),
        area: 0.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

/// A quarter of a torus round: major radius `big` round Z, minor radius `r`, the quarter of the
/// tube that faces up and out (a rounded top edge of a round boss), or in (a rounded hole edge).
fn torus(big: f64, r: f64, outer: bool) -> Face {
    let point = move |u: f64, v: f64| {
        let (t, p) = (u * FRAC_PI_2, v * FRAC_PI_2);
        let s = if outer { 1.0 } else { -1.0 };
        let rr = big + s * r * p.cos();
        [rr * t.cos(), rr * t.sin(), r * p.sin()]
    };
    let out = move |u: f64, v: f64| {
        let (t, p) = (u * FRAC_PI_2, v * FRAC_PI_2);
        let s = if outer { 1.0 } else { -1.0 };
        [s * p.cos() * t.cos(), s * p.cos() * t.sin(), p.sin()]
    };
    grid(12, point, out, "torus")
}

#[test]
fn the_mesh_gives_the_radius_of_a_convex_torus_round() {
    for (big, r) in [(20.0, 3.175), (12.0, 7.0), (40.0, 1.5)] {
        let got = mesh_radius(&torus(big, r, true)).expect("radius");
        assert!((got - r).abs() < 0.02 * r, "R{r} on {big}: {got}");
    }
}

#[test]
fn a_rounded_hole_edge_is_convex_across_the_round() {
    // The round of a hole's top edge: convex across, concave along the hole (a saddle).
    let got = mesh_radius(&torus(20.0, 2.0, false)).expect("radius");
    assert!((got - 2.0).abs() < 0.04, "{got}");
}

#[test]
fn an_inside_fillet_reads_concave() {
    // The tube's lower inner quarter seen from outside the material: normals point to the axis.
    let point = |u: f64, v: f64| {
        let (t, p) = (u * FRAC_PI_2, v * FRAC_PI_2);
        [10.0 + 4.0 * p.cos(), 4.0 * p.sin(), 30.0 * t]
    };
    let out = |_: f64, v: f64| {
        let p = v * FRAC_PI_2;
        [-p.cos(), -p.sin(), 0.0]
    };
    let got = mesh_radius(&grid(10, point, out, "torus")).expect("radius");
    assert!((got + 4.0).abs() < 0.08, "{got}");
}

#[test]
fn a_face_with_no_inner_vertices_gives_no_radius() {
    let f = grid(1, |u, v| [u, v, 0.0], |_, _| [0.0, 0.0, 1.0], "torus");
    assert_eq!(mesh_radius(&f), None);
}

fn brep_of(f: Face) -> Brep {
    Brep {
        volume: 0.0,
        faces: vec![f],
        edges: Vec::new(),
    }
}

#[test]
fn a_torus_round_is_a_round_with_the_radius_of_its_mesh() {
    let b = brep_of(torus(20.0, 3.175, true));
    let r = rounds(&b);
    assert_eq!(r.len(), 1);
    assert!(!r[0].exact && r[0].axis.is_none());
    assert!((r[0].radius - 3.175).abs() < 0.05, "{}", r[0].radius);
    // A radius read from the mesh is matched to the stock sizes within 2 %.
    assert_eq!(crate::edges::stock_radius(r[0].radius, false), Some((1, 8)));
}

/// The part of a sphere of radius `r` from the pole down to `down` radians, over `round` radians
/// of longitude: an eighth (a square corner) is FRAC_PI_2 by FRAC_PI_2.
fn sphere(r: f64, down: f64, round: f64) -> Face {
    let at = move |u: f64, v: f64| {
        let (t, p) = (u * round, v * down);
        [p.sin() * t.cos(), p.sin() * t.sin(), p.cos()]
    };
    let mut f = grid(12, move |u, v| scale(at(u, v), r), at, "sphere");
    f.area = round * r * r * (1.0 - down.cos());
    f
}

#[test]
fn a_sphere_corner_is_a_round_with_no_length() {
    let b = brep_of(sphere(3.175, FRAC_PI_2, FRAC_PI_2));
    let r = rounds(&b);
    assert_eq!(r.len(), 1);
    assert!(
        (r[0].radius - 3.175).abs() < 0.02 * 3.175,
        "{}",
        r[0].radius
    );
    assert!(!r[0].exact && r[0].axis.is_none());
    assert_eq!(r[0].length, 0.0, "a corner has no length along an edge");
}

#[test]
fn a_dome_is_not_an_edge_round() {
    // Half a sphere (2 pi r^2), a dome or a ball end: more than the quarter a corner can be.
    let b = brep_of(sphere(5.0, FRAC_PI_2, 2.0 * PI));
    assert!(rounds(&b).is_empty());
}

#[test]
fn one_edge_of_the_other_sign_does_not_turn_the_curvature() {
    // 17 convex edges, then the 90th per cent is a lone concave one: still convex.
    let mut k = vec![0.3; 17];
    k.extend([-0.305, 0.31, 0.32]);
    assert_eq!(curvature(k), Some(0.305));
    // Most of the large edges concave: concave.
    let mut k = vec![-0.3; 17];
    k.extend([0.305, -0.31, -0.32]);
    assert_eq!(curvature(k), Some(-0.305));
    assert_eq!(curvature(vec![0.3, 0.3]), None, "too few edges");
    assert_eq!(curvature(vec![0.0; 5]), None, "a flat face");
}

#[test]
fn an_odd_angle_with_no_faces_is_kept() {
    assert!(!crate::chamfers::only_chamfers(&[], &[1, 2]));
    assert!(crate::chamfers::only_chamfers(&[1, 2], &[1, 2, 3]));
    assert!(!crate::chamfers::only_chamfers(&[1, 4], &[1, 2, 3]));
}

#[test]
fn a_countersink_cone_is_a_chamfer_round_its_axis() {
    // A 45 degree cone from R3 at z 10 to R5 at z 12, round +Z, its normals up and to the axis.
    let point = |u: f64, v: f64| {
        let t = u * 2.0 * PI;
        let r = 3.0 + 2.0 * v;
        [r * t.cos(), r * t.sin(), 10.0 + 2.0 * v]
    };
    let out = |u: f64, _: f64| {
        let t = u * 2.0 * PI;
        [-t.cos(), -t.sin(), 1.0]
    };
    let mut f = grid(24, point, out, "cone");
    f.area = PI * (3.0 + 5.0) * 8f64.sqrt();
    let c = chamfers(&brep_of(f.clone()), &[[0.0, 0.0, 1.0]]);
    assert_eq!(c.len(), 1);
    // The facets of a 24-sided mesh lean a little more than the true cone: within 1 %.
    assert!((c[0].width - 8f64.sqrt()).abs() < 0.03, "{}", c[0].width);
    assert_eq!(c[0].axis, Some([0.0, 0.0, 1.0]));
    // Round no tool direction (here only X): not a chamfer a chamfer tool can cut.
    assert!(chamfers(&brep_of(f), &[[1.0, 0.0, 0.0]]).is_empty());
}

#[test]
fn on_a_large_radius_the_passes_follow_the_flat_scallop_formula() {
    // A convex arc of a very large radius is a flat floor: the stepover on it is the published
    // flat-floor stepover (data/formulas/formulas.jsonl, scallop-ball-flat).
    let (r, ball, h) = (1.0e6, 3.0, 0.01);
    let (step, _) = passes(r, 0.1, ball, h).expect("passes");
    let flat = formulas::scallop_stepover(ball, h).expect("flat");
    assert!(
        ((step * r) - flat).abs() < 1e-3 * flat,
        "{} vs {flat}",
        step * r
    );
}

#[test]
fn a_seven_mm_round_takes_about_thirty_passes_of_an_r3_ball() {
    let (step, n) = passes(7.0, FRAC_PI_2, 3.0, 0.01).expect("passes");
    // The cusp at r + h from the centre is the ball's distance from both ball centres.
    let c = 10.0;
    let d = 7.01;
    let back = (c * c + d * d - 2.0 * c * d * (step / 2.0).cos()).sqrt();
    assert!((back - 3.0).abs() < 1e-9, "{back}");
    assert_eq!(n, (FRAC_PI_2 / step).ceil() as u64 + 1);
    assert!((25..=32).contains(&n), "{n}");
    // A coarser scallop takes fewer passes; a larger ball too.
    assert!(passes(7.0, FRAC_PI_2, 3.0, 0.05).expect("p").1 < n);
    assert!(passes(7.0, FRAC_PI_2, 6.0, 0.01).expect("p").1 < n);
}

#[test]
fn no_passes_for_a_bad_input() {
    assert_eq!(passes(0.0, PI, 3.0, 0.01), None);
    assert_eq!(passes(7.0, PI, 3.0, 3.0), None);
    assert_eq!(passes(7.0, 0.0, 3.0, 0.01), None);
}
