//! Tests of the flat of a rubber lip (rubber_flat, rubber_knife) on round lips whose circles are
//! whole: one edge with both its ends at one point, as some CAD systems write them. The test parts
//! of data/mold/test-parts have the circles in halves.

use crate::rubber_flat::strip_under;
use crate::rubber_knife::find;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, sub, unit};
use std::f64::consts::{PI, TAU};

const FLAT_MIN: f64 = 0.25;
const WEDGE_MAX: f64 = 60.0;

/// A point at radius `r` and height `z`, `t` radians round the Z axis.
fn on(r: f64, z: f64, t: f64) -> V {
    [r * t.cos(), r * t.sin(), z]
}

/// The face between two whole circles (radius, height), its outside to the left of the way from
/// `p` to `q` in the (r, z) half plane, with `n` segments. Each circle has its first point twice.
fn turned(id: usize, kind: &str, p: [f64; 2], q: [f64; 2], n: usize) -> Face {
    let mut vertices = Vec::new();
    for i in 0..=n {
        let t = TAU * i as f64 / n as f64;
        vertices.push(on(p[0], p[1], t));
        vertices.push(on(q[0], q[1], t));
    }
    let mut triangles = Vec::new();
    for i in 0..n {
        let (a, b, c, d) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        triangles.push([a, c, b]);
        triangles.push([b, c, d]);
    }
    let normal = unit(cross(
        sub(vertices[2], vertices[0]),
        sub(vertices[1], vertices[0]),
    ));
    let slant = (q[0] - p[0]).hypot(q[1] - p[1]);
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: PI * (p[0] + q[0]) * slant,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

fn circle(faces: [usize; 2], r: f64, z: f64) -> Edge {
    Edge {
        faces: faces.to_vec(),
        line: false,
        a: on(r, z, 0.0),
        b: on(r, z, 0.0),
        mid: on(r, z, PI),
        normals: None,
    }
}

/// A round lip about radius 10 that rises 6 mm to a flat `tip` wide (0: to a line), from a foot
/// `foot` mm wide on each side of the radius. Only the lip: its foot is open.
fn lip(tip: f64, foot: f64) -> Brep {
    let (h, n) = (tip / 2.0, 48);
    let mut faces = vec![
        turned(0, "cone", [10.0 - h, 6.0], [10.0 - foot, 0.0], n),
        turned(1, "cone", [10.0 + foot, 0.0], [10.0 + h, 6.0], n),
    ];
    let mut edges = vec![circle([0, 1], 10.0, 6.0)];
    if tip > 0.0 {
        faces.push(turned(2, "plane", [10.0 + h, 6.0], [10.0 - h, 6.0], n));
        edges = vec![circle([1, 2], 10.0 + h, 6.0), circle([0, 2], 10.0 - h, 6.0)];
    }
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

#[test]
fn the_width_of_a_whole_ring_is_its_width() {
    for tip in [0.1, 0.2, 0.25, 1.0] {
        let b = lip(tip, 3.0);
        let w = strip_under(&b.faces[2], 2.0).expect("width");
        assert!((w - tip).abs() < 0.005 * tip, "{tip}: {w}");
        assert!(strip_under(&b.faces[2], tip * 0.99).is_none());
    }
    // The land round a shaft: a ring that is no plane.
    let land = turned(0, "cylinder", [10.0, 0.0], [10.0, 0.2], 48);
    let w = strip_under(&land, 2.0).expect("width");
    assert!((w - 0.2).abs() < 0.001, "{w}");
}

#[test]
fn a_whole_ring_under_the_limit_is_one_knife_edge() {
    let k = find(&lip(0.2, 3.0), FLAT_MIN, WEDGE_MAX);
    assert_eq!(k.len(), 1);
    assert!((k[0].flat - 0.2).abs() < 0.002, "{}", k[0].flat);
    assert!((k[0].wedge - 51.7).abs() < 1.0, "{}", k[0].wedge);
    assert_eq!(k[0].edges, [0, 1]);
    let mut faces = k[0].faces.clone();
    faces.sort_unstable();
    assert_eq!(faces, [0, 1, 2]);
}

#[test]
fn a_whole_ring_at_the_limit_or_on_a_wide_wedge_is_none() {
    assert!(find(&lip(0.25, 3.0), FLAT_MIN, WEDGE_MAX).is_empty());
    // A 0.1 mm flat on a lip of 2 x 45 degrees: no knife edge.
    assert!(find(&lip(0.1, 6.0), FLAT_MIN, WEDGE_MAX).is_empty());
}

#[test]
fn a_round_lip_that_runs_out_to_a_line_is_one_knife_edge() {
    let k = find(&lip(0.0, 3.0), FLAT_MIN, WEDGE_MAX);
    assert_eq!(k.len(), 1);
    assert_eq!((k[0].flat, k[0].edges.as_slice()), (0.0, &[0][..]));
}

#[test]
fn a_flat_that_is_a_side_of_a_sharp_wedge_is_reported_once() {
    // A flat 0.18 mm wide that leans: it meets the inner cone in a wedge of 52 degrees.
    let mut b = lip(0.2, 3.0);
    b.faces[0] = turned(0, "cone", [9.96, 6.16], [7.0, 0.0], 48);
    b.faces[1] = turned(1, "cone", [11.5, 0.0], [10.04, 6.0], 48);
    b.faces[2] = turned(2, "cone", [10.04, 6.0], [9.96, 6.16], 48);
    b.edges = vec![circle([1, 2], 10.04, 6.0), circle([0, 2], 9.96, 6.16)];
    let k = find(&b, FLAT_MIN, WEDGE_MAX);
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].flat, 0.0);
}
