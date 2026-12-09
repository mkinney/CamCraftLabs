//! The face mesher keeps each 3D boundary loop with its own (u, v) points.

use machinability::geom::{V, cross, len, sub};
use machinability_web::mesh::{PlaneChart, mesh_face};

fn square(lo: f64, hi: f64, ccw: bool) -> Vec<V> {
    let mut s = vec![[lo, lo, 0.0], [hi, lo, 0.0], [hi, hi, 0.0], [lo, hi, 0.0]];
    if !ccw {
        s.reverse();
    }
    s
}

/// A degenerate loop (under 3 points) before a hole must not shift the hole onto the wrong
/// points: the face is a 10 x 10 square with a 2 x 2 hole, area 96, all points in the square.
#[test]
fn a_degenerate_loop_does_not_shift_the_later_loops() {
    let chart = PlaneChart {
        o: [0.0; 3],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
    };
    let outer = square(0.0, 10.0, true);
    let hole = square(4.0, 6.0, false);
    let degenerate = vec![[50.0, 50.0, 0.0], [60.0, 50.0, 0.0]];
    for loops in [
        vec![outer.clone(), hole.clone()],
        vec![outer.clone(), degenerate.clone(), hole.clone()],
    ] {
        let m = mesh_face(&chart, &loops, 1.0, 0.1).expect("mesh");
        for v in &m.vertices {
            assert!(
                (0.0..=10.0).contains(&v[0]) && (0.0..=10.0).contains(&v[1]),
                "a vertex outside the face: {v:?}"
            );
        }
        let area: f64 = m
            .triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| m.vertices[i]);
                len(cross(sub(b, a), sub(c, a))) / 2.0
            })
            .sum();
        assert!((area - 96.0).abs() < 1e-9, "area {area}");
    }
}
