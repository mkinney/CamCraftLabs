//! The radius and the side of a round from the reader's torus and from the exact normals
//! (CamCraftLabs#1081). Provenance: our own test geometry.

use super::{inside_under, root_rounds, round_of, straight};
use crate::tangent_round_tests::face;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, scale};

/// A round of radius `r` about the y axis from the direction 0 to `turn` degrees, 10 mm long,
/// between two planes, with exact normals. The normals of an inside round look at the axis.
fn part(r: f64, turn: f64, inside: bool) -> Brep {
    let out = |t: f64| -> V { [t.to_radians().sin(), 0.0, -t.to_radians().cos()] };
    let at = |t: f64, y: f64| {
        let p = scale(out(t), r);
        [p[0], y, p[2]]
    };
    let sign = if inside { -1.0 } else { 1.0 };
    let normal = |t: f64| scale(out(t), sign);
    let rows = 6_u32;
    let mut vertices = Vec::new();
    for k in 0..=rows {
        let t = turn * f64::from(k) / f64::from(rows);
        vertices.extend([at(t, 0.0), at(t, 10.0)]);
    }
    let tris = (0..rows as usize)
        .flat_map(|k| [[2 * k, 2 * k + 1, 2 * k + 3], [2 * k, 2 * k + 3, 2 * k + 2]])
        .collect();
    let round = face(0, "other", vertices, tris, |p| scale(p, sign));
    let flat = |id: usize, t: f64| {
        let n = normal(t);
        let (a, b) = (at(t, 0.0), at(t, 10.0));
        let way = scale([-n[2], 0.0, n[0]], 5.0);
        let c = [a[0] + way[0], 5.0, a[2] + way[2]];
        face(id, "plane", vec![a, b, c], vec![[0, 1, 2]], move |_| n)
    };
    let edge = |id: usize, t: f64| Edge {
        faces: vec![0, id],
        line: true,
        a: at(t, 0.0),
        b: at(t, 10.0),
        mid: at(t, 5.0),
        normals: Some([normal(t), normal(t)]),
    };
    Brep {
        volume: 0.0,
        faces: vec![round, flat(1, 0.0), flat(2, turn)],
        edges: vec![edge(1, 0.0), edge(2, turn)],
    }
}

#[test]
fn a_freeform_round_has_the_radius_of_its_normals() {
    for (r, turn, inside) in [(0.3, 90.0, true), (2.5, 90.0, false), (8.0, 30.0, true)] {
        let b = part(r, turn, inside);
        let got = round_of(&b, &b.faces[0]).expect("a round");
        assert!((got.radius - r).abs() < 1e-9, "{got:?}, not {r}");
        assert_eq!(got.inside, inside);
        let line = straight(&b);
        assert_eq!(line.len(), 1);
        assert!((line[0].turn - turn).abs() < 1e-6);
        assert_eq!(inside_under(&b, r + 0.1).len(), usize::from(inside));
        assert!(inside_under(&b, r - 0.01).is_empty());
    }
}

/// Without the exact normals, or with a turn of a few degrees, there is no radius to give.
#[test]
fn a_round_without_normals_or_with_a_small_turn_has_no_radius() {
    let small = part(20.0, 5.0, true);
    assert_eq!(round_of(&small, &small.faces[0]), None);
    let mut old = part(1.0, 90.0, true);
    for e in &mut old.edges {
        e.normals = None;
    }
    assert_eq!(round_of(&old, &old.faces[0]), None);
    assert!(straight(&old).is_empty() && inside_under(&old, 5.0).is_empty());
}

#[test]
fn a_torus_has_the_radius_that_the_reader_gives() {
    let torus = |radius: Option<f64>, concave: Option<bool>| {
        let mut b = part(1.0, 90.0, true);
        b.faces[0] = Face {
            kind: "torus".into(),
            radius,
            concave,
            ..b.faces[0].clone()
        };
        b
    };
    let b = torus(Some(4.0), Some(true));
    let got = round_of(&b, &b.faces[0]).expect("a round");
    assert_eq!((got.radius, got.inside), (4.0, true));
    // The corner of two walls of 6 mm; in a wall of 3 mm it is no small round of its corner.
    assert_eq!(root_rounds(&b, 6.0), [0]);
    assert!(root_rounds(&b, 3.0).is_empty());
    let outside = torus(Some(4.0), Some(false));
    assert!(root_rounds(&outside, 6.0).is_empty() && inside_under(&outside, 5.0).is_empty());
    // An older reader gives none.
    let old = torus(None, None);
    assert_eq!(round_of(&old, &old.faces[0]), None);
}
