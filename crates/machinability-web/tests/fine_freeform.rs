//! `step::read_within` on freeform faces: sampled triangles of the fine mesh are as near as asked
//! to a ten times finer mesh of the same face (CamCraftLabs#668).

use machinability::brep::Face;
use machinability::geom::{V, add, cross, dot, len, scale, sub};
use machinability_web::step;
use std::path::Path;

const FINE: f64 = 0.02;

/// The distance from `p` to the triangle: to its plane when `p` is over it, else to an edge.
fn distance(p: V, t: [V; 3]) -> f64 {
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let l = len(n);
    let edge = |k: usize| (t[k], t[(k + 1) % 3]);
    if l > 1e-15 {
        let over = (0..3).all(|k| {
            let (a, b) = edge(k);
            dot(cross(sub(b, a), sub(p, a)), n) >= 0.0
        });
        if over {
            return (dot(sub(p, t[0]), n) / l).abs();
        }
    }
    (0..3)
        .map(|k| {
            let (a, b) = edge(k);
            let d = sub(b, a);
            let s = (dot(sub(p, a), d) / dot(d, d).max(1e-30)).clamp(0.0, 1.0);
            len(sub(p, add(a, scale(d, s))))
        })
        .fold(f64::MAX, f64::min)
}

fn triangle(f: &Face, t: [usize; 3]) -> [V; 3] {
    t.map(|i| f.vertices[i])
}

/// The worst distance of about 40 triangle centres of `f` from the mesh `exact`.
fn worst(f: &Face, exact: &Face) -> f64 {
    let every = (f.triangles.len() / 40).max(1);
    let mut worst = 0.0f64;
    for t in f.triangles.iter().step_by(every) {
        let [a, b, c] = triangle(f, *t);
        let p = scale(add(add(a, b), c), 1.0 / 3.0);
        let near = exact
            .triangles
            .iter()
            .map(|t| distance(p, triangle(exact, *t)))
            .fold(f64::MAX, f64::min);
        worst = worst.max(near);
    }
    worst
}

#[test]
fn freeform_faces_are_as_near_as_asked() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability/parts");
    for name in ["loft_overhang.step", "loft_boss.step", "spline_logo.step"] {
        let text = std::fs::read_to_string(dir.join(name)).expect("text");
        let fine = step::read_within(&text, FINE).expect("the fine mesh");
        let exact = step::read_within(&text, FINE / 10.0).expect("the finer mesh");
        let mut seen = 0;
        for (f, e) in fine.faces.iter().zip(&exact.faces) {
            if f.kind != "other" {
                continue;
            }
            seen += 1;
            let w = worst(f, e);
            // The finer mesh may itself be a tenth of the limit off.
            assert!(w <= FINE * 1.1, "{name} face {}: {w:.4} mm", f.id);
        }
        assert!(seen > 0, "{name} has a freeform face");
    }
}
