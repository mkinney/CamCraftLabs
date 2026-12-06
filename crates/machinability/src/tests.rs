//! Unit tests of the geometry helpers.

use crate::geom::{Mesh, Tri, cross, dot, sample_surface, unit};

fn square() -> Mesh {
    let n = [0.0, 0.0, 1.0];
    let t = |a, b, c| Tri {
        a,
        b,
        c,
        n,
        face: 0,
        area: 50.0,
    };
    Mesh {
        tris: vec![
            t([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]),
            t([0.0, 0.0, 0.0], [10.0, 10.0, 0.0], [0.0, 10.0, 0.0]),
        ],
        lo: [0.0; 3],
        hi: [10.0, 10.0, 0.0],
    }
}

#[test]
fn ray_hits_from_both_sides_and_misses_outside() {
    let m = square();
    let up = m.hit([5.0, 5.0, -3.0], [0.0, 0.0, 1.0]).map(|h| h.0);
    assert!(up.is_some_and(|t| (t - 3.0).abs() < 1e-9));
    assert!(m.blocked([5.0, 5.0, 3.0], [0.0, 0.0, -1.0]));
    assert!(!m.blocked([5.0, 5.0, 3.0], [0.0, 0.0, 1.0]));
    assert!(!m.blocked([15.0, 5.0, -3.0], [0.0, 0.0, 1.0]));
}

#[test]
fn samples_cover_the_area_once() {
    let m = square();
    let s = sample_surface(&m, 1.0);
    let area: f64 = s.iter().map(|x| x.w).sum();
    assert!((area - 100.0).abs() < 1e-6, "{area}");
    assert!(
        s.iter()
            .all(|x| (0.0..=10.0).contains(&x.p[0]) && (0.0..=10.0).contains(&x.p[1]))
    );
}

#[test]
fn vector_helpers() {
    assert_eq!(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
    assert!((dot(unit([3.0, 0.0, 4.0]), [1.0, 0.0, 0.0]) - 0.6).abs() < 1e-12);
    assert_eq!(unit([0.0; 3]), [0.0; 3]);
}
