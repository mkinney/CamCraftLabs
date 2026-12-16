//! The corner patch where three roundings meet is tangent to them (CamCraftLabs#565): a coarsely
//! meshed sphere octant beside its cylinder must not look like a sharp edge.

use machinability::brep::Face;
use mold::topo::is_sharp;

/// A face of `kind` from a grid of points of `at(u, v)`, u and v in [0, 1].
fn face(kind: &str, at: impl Fn(f64, f64) -> [f64; 3], steps: usize) -> Face {
    let n = steps + 1;
    let vertices: Vec<[f64; 3]> = (0..n * n)
        .map(|k| at((k / n) as f64 / steps as f64, (k % n) as f64 / steps as f64))
        .collect();
    let mut triangles = Vec::new();
    for i in 0..steps {
        for j in 0..steps {
            let k = i * n + j;
            triangles.push([k, k + n, k + 1]);
            triangles.push([k + 1, k + n, k + n + 1]);
        }
    }
    Face {
        id: 0,
        kind: kind.into(),
        area: 1.0,
        normal: [0.0; 3],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

#[test]
fn a_sphere_patch_is_tangent_to_the_cylinder_it_runs_into() {
    use std::f64::consts::FRAC_PI_2;
    let c = [5.0, -3.0, 2.0];
    // The sphere octant of radius 1 about `c`, meshed with two steps (45 degrees each).
    let sphere = face(
        "sphere",
        |u, v| {
            let (a, b) = (u * FRAC_PI_2, v * FRAC_PI_2);
            [
                c[0] + b.cos() * a.cos(),
                c[1] + b.cos() * a.sin(),
                c[2] + b.sin(),
            ]
        },
        2,
    );
    // The cylinder along -y that leaves the octant at its y = c edge, meshed finely.
    let mut cylinder = face(
        "cylinder",
        |u, v| {
            let b = v * FRAC_PI_2;
            [c[0] + b.cos(), c[1] - u, c[2] + b.sin()]
        },
        16,
    );
    cylinder.origin = Some(c);
    cylinder.axis = Some([0.0, 1.0, 0.0]);
    cylinder.radius = Some(1.0);
    cylinder.concave = Some(false);
    let b = FRAC_PI_2 / 3.0;
    let mid = [c[0] + b.cos(), c[1], c[2] + b.sin()];
    assert!(!is_sharp(&sphere, &cylinder, mid));
    // A plane across the edge is still sharp.
    let wall = face("plane", |u, v| [c[0] + 2.0 * u, c[1], c[2] + 2.0 * v], 1);
    assert!(is_sharp(&sphere, &wall, mid));
}
