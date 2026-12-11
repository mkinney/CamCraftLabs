//! The mold pieces picture (CamCraftLabs#237): each solid is cut into a closed surface with its
//! normals outward, clipped to the block and split at the parting plane; the open mold lifts
//! the moving half and all in it.

mod make_common;

use machinability::geom::{V, add, cross, dot, len, scale, sub};
use mold::picture::{KINDS, clip, kind, pieces, solid};
use mold::shape::Shape;

fn shapes() -> Vec<Shape> {
    vec![
        Shape::Box {
            min: [1.0, 2.0, 3.0],
            max: [4.0, 7.0, 5.0],
        },
        Shape::Cylinder {
            base: [0.0, 0.0, 0.0],
            axis: [1.0, 0.0, 0.0],
            radius: 2.0,
            height: 10.0,
        },
        Shape::Frustum {
            base: [5.0, 5.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            radius: 1.0,
            taper_deg: 1.2,
            length: 20.0,
        },
        Shape::Frustum {
            base: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, -1.0],
            radius: 1.0,
            taper_deg: 45.0,
            length: 3.0,
        },
        Shape::Sphere {
            center: [1.0, 1.0, 1.0],
            radius: 5.0,
        },
    ]
}

#[test]
fn each_solid_is_closed_faces_out_and_holds_its_volume() {
    for s in shapes() {
        let tris = solid(&s);
        assert!(!tris.is_empty(), "{s:?}");
        let (mut flux, mut vol) = ([0.0; 3], 0.0);
        let (lo, hi) = s.bounds();
        let mid = scale(add(lo, hi), 0.5);
        for (p, n) in &tris {
            let (a, b, c) = (p[0], p[1], p[2]);
            let an = cross(sub(b, a), sub(c, a));
            // The winding agrees with the normal, and the normal points out.
            assert!(dot(an, *n) > 0.0, "{s:?}: winding");
            let g = scale(add(add(a, b), c), 1.0 / 3.0);
            assert!(dot(*n, sub(g, mid)) >= 0.0, "{s:?}: inward face");
            flux = add(flux, scale(an, 0.5));
            // Divergence theorem: the volume is the sum of the signed tetrahedra.
            vol += dot(a, cross(b, c)) / 6.0;
        }
        // A closed surface: the area vectors sum to nothing.
        assert!(
            len(flux) < 1e-6 * s.volume().max(1.0),
            "{s:?}: open, {flux:?}"
        );
        let tol = if matches!(s, Shape::Sphere { .. }) {
            0.05
        } else {
            0.02
        };
        assert!(
            (vol / s.volume() - 1.0).abs() < tol,
            "{s:?}: volume {vol} for {}",
            s.volume()
        );
    }
}

#[test]
fn clipping_keeps_one_side_of_a_plane() {
    let t: Vec<V> = vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
    let area = |p: &[V]| {
        (1..p.len().saturating_sub(1))
            .map(|i| len(cross(sub(p[i], p[0]), sub(p[i + 1], p[0]))) / 2.0)
            .sum::<f64>()
    };
    let left = clip(&t, 0, 1.0, false);
    let right = clip(&t, 0, 1.0, true);
    assert!((area(&left) - 1.5).abs() < 1e-12 && (area(&right) - 0.5).abs() < 1e-12);
    assert!(left.iter().all(|p| p[0] <= 1.0) && right.iter().all(|p| p[0] >= 1.0));
    assert_eq!(clip(&t, 2, 0.5, true).len(), 0);
    assert_eq!(clip(&t, 2, -0.5, true), t);
}

#[test]
fn the_open_mold_lifts_the_moving_half_and_stays_in_the_block() {
    for (case, part, machine, material, _) in make_common::CASES {
        let m = make_common::made(part, machine, material, false);
        let p = &m.plan;
        let b = make_common::part(part);
        let lift = 30.0;
        let (mesh, lines) = pieces(&b, p, lift);
        let (lo, hi, z) = (p.block_min, p.block_max, p.parting);
        let e = 1e-6;
        let mut seen = [false; 5];
        for t in &mesh.tris {
            seen[t.face] = true;
            let pts = [t.a, t.b, t.c];
            let below = pts.iter().all(|q| q[2] <= z + e);
            let above = pts.iter().all(|q| q[2] >= z + lift - e);
            // No triangle bridges the gap: each is in one half.
            assert!(
                below || above,
                "{case}: a triangle across the parting plane"
            );
            for q in pts {
                let zq = if above { q[2] - lift } else { q[2] };
                for (k, v) in [q[0], q[1], zq].into_iter().enumerate() {
                    assert!(
                        v >= lo[k] - e && v <= hi[k] + e,
                        "{case}: outside the block"
                    );
                }
            }
        }
        // Every kind of piece is drawn: cavity, feed, vents, ejector pins and dowels. A gravity
        // mold has no ejector pins (CamCraftLabs#235: the casting is taken out by hand).
        let pins = !p.pins.is_empty();
        assert_eq!(seen, [true, true, true, pins, true], "{case}");
        assert_eq!(pins, p.cast.is_none(), "{case}");
        // The two halves' edges: 12 each, the lower ending at the plane, the upper lifted.
        assert_eq!(lines.len(), 24);
        assert!(lines[..12].iter().all(|(a, b)| a[2].max(b[2]) <= z + e));
        assert!(
            lines[12..]
                .iter()
                .all(|(a, b)| a[2].min(b[2]) >= z + lift - e)
        );
        // The cavity is the part scaled by the shrinkage about the plan's origin.
        let top = mesh
            .tris
            .iter()
            .filter(|t| t.face == 0)
            .flat_map(|t| [t.a[2], t.b[2], t.c[2]])
            .fold(f64::MIN, f64::max);
        let part_top = b
            .faces
            .iter()
            .flat_map(|f| f.vertices.iter())
            .map(|v| v[2])
            .fold(f64::MIN, f64::max);
        let want = p.origin[2] + (part_top - p.origin[2]) * p.factor + lift;
        assert!(
            (top - want).abs() < 1e-6,
            "{case}: cavity top {top}, want {want}"
        );
        // Closed: nothing is lifted.
        let (closed, _) = pieces(&b, p, 0.0);
        assert!(closed.tris.iter().all(|t| t.a[2] <= hi[2] + e));
    }
}

#[test]
fn each_cut_has_a_kind_with_a_colour() {
    let m = make_common::made("clean", "morgan-g100t", "pp", false);
    for c in &m.plan.cuts {
        let k = kind(&c.rule);
        assert!(
            k > 0 && KINDS[k].colour.is_some(),
            "{}: {}",
            c.piece,
            c.rule
        );
    }
    assert_eq!(kind("MOLD-VENT"), 2);
    assert_eq!(kind("MOLD-COLD-SLUG"), 3);
    assert_eq!(kind("MOLD-ALIGN"), 4);
}
