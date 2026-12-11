//! Unit tests of the geometry helpers.

use crate::geom::{Mesh, Tri, cross, dot, sample_count, sample_surface, unit};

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
        ..Default::default()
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
fn samples_are_allocated_at_their_final_size() {
    // CamCraftLabs#315: a list grown by doubling held up to three times the points at its peak.
    let mut m = square();
    // A sliver gets the most points (k * k with k clamped to 60) for its small area.
    m.tris.push(Tri {
        a: [0.0, 0.0, 0.0],
        b: [100.0, 0.0, 0.0],
        c: [100.0, 0.5, 0.0],
        n: [0.0, 0.0, 1.0],
        face: 1,
        area: 25.0,
    });
    let s = sample_surface(&m, 1.0);
    // The square's halves: 15 steps along the 14.1 mm diagonal; the sliver: 100 steps, held to 60.
    assert_eq!(s.len(), 15 * 15 * 2 + 60 * 60);
    assert_eq!(s.capacity(), s.len());
    assert_eq!(sample_count(&m, 1.0), s.len());
}

#[test]
fn vector_helpers() {
    assert_eq!(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
    assert!((dot(unit([3.0, 0.0, 4.0]), [1.0, 0.0, 0.0]) - 0.6).abs() < 1e-12);
    assert_eq!(unit([0.0; 3]), [0.0; 3]);
}
