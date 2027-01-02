//! A ring (torus) whose mesh is cut open along its seam, as another reader may write a whole ring:
//! its edges say nothing about the rest of it (CamCraftLabs#1617).
//! Provenance: our own tests.

use super::*;

/// Steps of the mesh round the axis and round the tube.
const ROUND: usize = 24;
const TUBE: usize = 12;

/// A ring that leans by `lean` degrees about Y and lies `beside` the axis Z, its tube of the radius 3
/// at 6 from its own axis, from the angle 0 to the share `part` of a turn.
fn ring(lean: f64, beside: f64, part: f64) -> Face {
    let (s, c) = lean.to_radians().sin_cos();
    let point = |i: usize, j: usize| {
        let (sin, cos) = (TAU * part * i as f64 / ROUND as f64).sin_cos();
        let (up, out) = (TAU * j as f64 / TUBE as f64).sin_cos();
        let (x, y, z) = ((6.0 + 3.0 * out) * cos, (6.0 + 3.0 * out) * sin, 3.0 * up);
        [x * c + z * s + beside, y, z * c - x * s]
    };
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    for i in 0..=ROUND {
        vertices.extend((0..=TUBE).map(|j| point(i, j)));
    }
    for i in 0..ROUND {
        for j in 0..TUBE {
            let a = i * (TUBE + 1) + j;
            let b = a + TUBE + 1;
            triangles.extend([[a, b, b + 1], [a, b + 1, a + 1]]);
        }
    }
    Face {
        id: 0,
        kind: "torus".into(),
        area: 0.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: Some(3.0),
        concave: Some(false),
        tolerance: 0.0,
        vertices,
        triangles,
    }
}

fn frame() -> Frame {
    Frame {
        o: [0.0; 3],
        z: [0.0, 0.0, 1.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
    }
}

#[test]
fn the_seam_of_a_ring_does_not_tell_where_the_ring_is() {
    for (lean, beside) in [(0.0, 0.0), (1.0, 1.0), (2.0, 1.0)] {
        for part in [1.0, 0.5, 0.25] {
            let f = ring(lean, beside, part);
            // The mesh of the seam closes again where the ring does.
            let mut edges = border(&f);
            if part == 1.0 {
                assert!(edges.is_empty());
                edges = vec![[f.vertices[0], f.vertices[1]]];
            }
            assert!(!told(&f, &frame(), &edges), "{lean} {beside} {part}");
        }
    }
}

/// The upper half of the tube has an edge inside and one outside, all round the axis.
#[test]
fn the_edges_round_the_axis_do() {
    let mut f = ring(0.0, 0.0, 1.0);
    let upper = |t: &[usize; 3]| t.iter().all(|k| k % (TUBE + 1) <= TUBE / 2);
    f.triangles.retain(upper);
    let used: Vec<usize> = f.triangles.iter().flatten().copied().collect();
    let far = f.vertices[0];
    for (k, v) in f.vertices.iter_mut().enumerate() {
        if !used.contains(&k) {
            *v = far;
        }
    }
    assert!(told(&f, &frame(), &border(&f)));
}
