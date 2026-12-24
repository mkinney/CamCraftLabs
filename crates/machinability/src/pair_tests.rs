//! The contact of each pair and what lies between its faces, against a count by rays through the mesh.
//! Provenance: our own test.

use super::*;
use crate::geom::{Mesh, add, scale};
use crate::settings::six_axes;

/// Rays across the box round the contact, this many each way.
const RAYS: i32 = 60;

/// The contact of a pair, the air behind it, and the part of it with material all the way, counted by rays from below the one face to above the other.
fn counted(mesh: &Mesh, p: &Pair, d: V) -> (f64, Between) {
    let along = unit(cross(p.normal, d));
    let (a, u) = (p.meet.along, p.meet.up);
    let cell = (a[1] - a[0]) * (u[1] - u[0]) / f64::from(RAYS * RAYS);
    let (mut area, mut between) = (0.0, Between::default());
    for i in 0..RAYS {
        for j in 0..RAYS {
            let part = |k: i32, [lo, hi]: [f64; 2]| {
                lo + (hi - lo) * (f64::from(k) + 0.5) / f64::from(RAYS)
            };
            let foot = add(scale(along, part(i, a)), scale(d, part(j, u)));
            let mut at = p.ends[0] - 1.0;
            let mut hits = Vec::new();
            while let Some((far, _)) = mesh.hit(add(foot, scale(p.normal, at)), p.normal) {
                at += far + 1e-6;
                hits.push(at);
            }
            let on = |x: Option<&f64>, end: f64| x.is_some_and(|x| (x - end).abs() < 1e-3);
            if on(hits.first(), p.ends[0]) && on(hits.last(), p.ends[1]) && hits.len() % 2 == 0 {
                area += cell;
                let inside: f64 = hits.chunks(2).map(|h| h[1] - h[0]).sum();
                between.air += cell * (p.gap - inside);
                between.unbroken += if hits.len() == 2 { cell } else { 0.0 };
            }
        }
    }
    (area, between)
}

#[test]
fn the_material_between_the_jaws_is_that_of_a_count_by_rays() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let mut pairs = 0;
    for name in [
        "mold/examples/housing-side-hole",
        "mold/parts/draft",
        "mold/parts/wall",
        "machinability/parts/sheet_bracket",
        "machinability/parts/cross_holes",
        "machinability/parts/machinability_demo",
        "machinability/parts/through_holes",
    ] {
        let b = crate::reader::load(&format!("{root}/{name}.brep.json")).expect("load");
        let mesh = Mesh::from_brep(&b);
        for d in six_axes() {
            for p in every(&b, d, &[], 3.0) {
                let p = p.measured(&b, d);
                // A face with holes in it hides other faces in the same plane from the rays.
                let (area, rays) = counted(&mesh, &p, d);
                let room = 0.05 * p.meet.area;
                if (area - p.meet.area).abs() > room {
                    continue;
                }
                let what = format!("{name} {d:?} {:?}: {:?} {rays:?}", p.faces, p.between);
                assert!((rays.air - p.between.air).abs() <= room * p.gap, "{what}");
                assert!((rays.unbroken - p.between.unbroken).abs() <= room, "{what}");
                pairs += 1;
            }
        }
    }
    assert!(pairs > 60, "{pairs}");
}
