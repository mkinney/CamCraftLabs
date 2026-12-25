//! Which tori and freeform faces go all the way round (CamCraftLabs#1081).
//! Provenance: our own test geometry.

use super::whole_rounds;
use crate::round_radius::{inside_under, root_rounds, straight};
use crate::tangent_round_tests::face;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, scale};

const R: f64 = 2.0;

/// From the centre of the round to its wall, at `t` degrees round the z axis.
fn way(t: f64) -> V {
    [t.to_radians().cos(), t.to_radians().sin(), 0.0]
}

/// The pieces between the directions `at` (degrees), `levels` of each on top of each other, 5 mm
/// along z. With `inside` the normals look at the axis. Beside the last pieces there is a plane.
fn wall(at: &[f64], levels: usize, inside: bool) -> Brep {
    let sign = if inside { -1.0 } else { 1.0 };
    let (columns, closed) = (at.len() - 1, at[at.len() - 1] - at[0] > 359.0);
    let plane = columns * levels;
    let id = |c: usize, l: usize| l * columns + c;
    let point = |t: f64, z: f64| add(scale(way(t), R), [0.0, 0.0, z]);
    let edge = |faces: [usize; 2], line: bool, [a, mid, b]: [V; 3], t: f64| Edge {
        faces: faces.to_vec(),
        line,
        a,
        b,
        mid,
        normals: Some([scale(way(t), sign); 2]),
    };
    let mut edges = Vec::new();
    for l in 0..levels {
        let z = 5.0 * l as f64;
        for (k, t) in at.iter().enumerate() {
            let faces = match (k, closed) {
                (0, true) => continue,
                (0, false) => [plane, id(0, l)],
                (k, true) if k == columns => [id(k - 1, l), id(0, l)],
                (k, false) if k == columns => [id(k - 1, l), plane],
                (k, _) => [id(k - 1, l), id(k, l)],
            };
            let line = [0.0, 2.5, 5.0].map(|d| point(*t, z + d));
            edges.push(edge(faces, true, line, *t));
        }
    }
    for c in 0..columns {
        let (from, to) = (at[c], at[c + 1]);
        let mid = (from + to) / 2.0;
        for l in 0..=levels {
            let below = if l > 0 { id(c, l - 1) } else { plane };
            let above = if l < levels { id(c, l) } else { plane };
            let arc = [from, mid, to].map(|t| point(t, 5.0 * l as f64));
            edges.push(edge([below, above], false, arc, mid));
        }
    }
    let one = |id: usize, kind: &str| {
        let corners = vec![point(0.0, 0.0), point(90.0, 0.0), point(0.0, 5.0)];
        face(id, kind, corners, vec![[0, 1, 2]], |p| p)
    };
    let mut faces: Vec<Face> = (0..plane).map(|k| one(k, "other")).collect();
    faces.push(one(plane, "plane"));
    Brep {
        volume: 0.0,
        faces,
        edges,
    }
}

#[test]
fn the_pieces_of_a_hole_or_a_pin_go_all_the_way_round() {
    let quarters = [0.0, 90.0, 180.0, 270.0, 360.0];
    for at in [&[0.0, 180.0, 360.0][..], &quarters, &[0.0, 270.0, 360.0]] {
        for (levels, inside) in [(1, true), (2, true), (1, false)] {
            let b = wall(at, levels, inside);
            let count = (at.len() - 1) * levels;
            assert_eq!(whole_rounds(&b).len(), count, "{at:?} {levels} {inside}");
            assert!(inside_under(&b, 5.0).is_empty() && straight(&b).is_empty());
        }
    }
}

/// A slot end, three quarters of a circle, and a long fillet in five pieces: these turn by 450
/// degrees in all, but they meet at arcs across the round.
#[test]
fn a_round_that_stops_is_a_corner() {
    for (at, levels) in [
        (&[0.0, 180.0][..], 1),
        (&[0.0, 90.0, 180.0, 270.0], 1),
        (&[0.0, 90.0], 5),
    ] {
        let b = wall(at, levels, true);
        assert!(whole_rounds(&b).is_empty(), "{at:?} {levels}");
        assert_eq!(inside_under(&b, 5.0).len(), 1, "{at:?} {levels}");
    }
}

/// The ring at the foot of a cup, a torus in `n` pieces: each turns by 90 degrees across the tube,
/// whatever it turns about the axis of the cup. `far` is the radius of the middle of the tube.
fn ring(far: f64, n: usize) -> Brep {
    let step = 360.0 / n as f64;
    // At `t` degrees about the axis, `q` degrees down from the wall to the floor.
    let normal = |t: f64, q: f64| {
        let (s, c) = q.to_radians().sin_cos();
        add(scale(way(t), -c), [0.0, 0.0, s])
    };
    let point = |t: f64, q: f64| add(scale(way(t), far), scale(normal(t, q), -R));
    let edge = |faces: [usize; 2], [a, mid, b]: [(f64, f64); 3]| Edge {
        faces: faces.to_vec(),
        line: false,
        a: point(a.0, a.1),
        b: point(b.0, b.1),
        mid: point(mid.0, mid.1),
        normals: Some([normal(mid.0, mid.1); 2]),
    };
    let mut edges = Vec::new();
    for k in 0..n {
        let t = step * k as f64;
        let before = (k + n - 1) % n;
        if before != k {
            edges.push(edge([before, k], [(t, 0.0), (t, 45.0), (t, 90.0)]));
        }
        for q in [0.0, 90.0] {
            let circle = [(t, q), (t + step / 2.0, q), (t + step, q)];
            edges.push(edge([k, n], circle));
        }
    }
    let one = |id: usize, kind: &str| Face {
        radius: (id < n).then_some(R),
        concave: (id < n).then_some(true),
        ..face(
            id,
            kind,
            vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
            |p| p,
        )
    };
    let mut faces: Vec<Face> = (0..n).map(|k| one(k, "torus")).collect();
    faces.push(one(n, "plane"));
    Brep {
        volume: 0.0,
        faces,
        edges,
    }
}

/// Also where the circle on the floor is as large as the tube (`far` = the radius), and at the foot
/// of a narrow hole.
#[test]
fn the_ring_at_the_foot_of_a_cup_is_a_corner() {
    for far in [0.2, 1.0, 2.0, 4.0, 30.0] {
        for n in [1, 2, 3, 4, 8] {
            let b = ring(far, n);
            assert!(whole_rounds(&b).is_empty(), "far {far}, {n} pieces");
            assert_eq!(inside_under(&b, 5.0).len(), 1, "far {far}, {n} pieces");
            assert_eq!(root_rounds(&b, 5.0).len(), n, "far {far}, {n} pieces");
        }
    }
}

/// The bend of a bore, a quarter of a torus whose tube is in `n` pieces; one piece has whole circles
/// at its two ends.
fn bend(far: f64, n: usize) -> Brep {
    let step = 360.0 / n as f64;
    // At `t` degrees along the bend, `q` degrees round the tube.
    let normal = |t: f64, q: f64| {
        let (s, c) = q.to_radians().sin_cos();
        add(scale(way(t), -c), [0.0, 0.0, -s])
    };
    let point = |t: f64, q: f64| add(scale(way(t), far), scale(normal(t, q), -R));
    let mut b = ring(far, n);
    b.edges.clear();
    let mut edge = |faces: [usize; 2], [a, mid, z]: [(f64, f64); 3]| {
        b.edges.push(Edge {
            faces: faces.to_vec(),
            line: false,
            a: point(a.0, a.1),
            b: point(z.0, z.1),
            mid: point(mid.0, mid.1),
            normals: Some([normal(mid.0, mid.1); 2]),
        });
    };
    for k in 0..n {
        let q = step * k as f64;
        if n > 1 {
            edge([(k + n - 1) % n, k], [(0.0, q), (45.0, q), (90.0, q)]);
        }
        for t in [0.0, 90.0] {
            edge([k, n], [(t, q), (t, q + step / 2.0), (t, q + step)]);
        }
    }
    b
}

#[test]
fn the_bend_of_a_bore_is_no_corner() {
    for far in [2.5, 8.0, 30.0] {
        for n in [1, 2, 3, 4] {
            let b = bend(far, n);
            assert_eq!(whole_rounds(&b).len(), n, "far {far}, {n} pieces");
            assert!(inside_under(&b, 5.0).is_empty() && root_rounds(&b, 5.0).is_empty());
        }
    }
}
