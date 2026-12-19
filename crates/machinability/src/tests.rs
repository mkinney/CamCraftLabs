//! Unit tests of the geometry helpers, and the test block that the hole rules share.

use crate::brep::Brep;
use crate::geom::{Mesh, Tri, V, cross, dot, sample_count, sample_surface, unit};
use crate::reader;
use std::f64::consts::PI;

/// `deep_hole` (a 40 x 40 x 30 block with a D4 blind hole from z 6 to 30) with the hole made
/// `d` wide and `depth` mm deep.
pub(crate) fn block_with_hole(d: f64, depth: f64) -> Brep {
    let path = format!(
        "{}/../../data/machinability/parts/deep_hole.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut b = reader::load(&path).unwrap_or_else(|e| panic!("{e}"));
    let (r0, r) = (2.0, d / 2.0);
    let floor = 30.0 - depth;
    let fix = |v: &mut V| {
        let rad = v[0].hypot(v[1]);
        let on_floor = (v[2] - 6.0).abs() < 1e-6 && rad < r0 + 1e-3;
        if (rad - r0).abs() < 1e-3 || on_floor {
            v[0] *= r / r0;
            v[1] *= r / r0;
        }
        if on_floor {
            v[2] = floor;
        }
    };
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(fix);
        match f.kind.as_str() {
            "cylinder" => {
                f.radius = Some(r);
                f.origin = Some([0.0, 0.0, floor]);
                f.area = 2.0 * PI * r * depth;
            }
            "plane" if f.origin.is_some_and(|o| (o[2] - 6.0).abs() < 1e-6) => {
                f.origin = Some([0.0, 0.0, floor]);
                f.area = PI * r * r;
            }
            "plane" if f.normal[2] > 0.9999 => f.area -= PI * (r * r - r0 * r0),
            _ => {}
        }
    }
    for e in &mut b.edges {
        fix(&mut e.a);
        fix(&mut e.b);
        fix(&mut e.mid);
    }
    b.volume = 40.0 * 40.0 * 30.0 - PI * r * r * depth;
    b
}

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
