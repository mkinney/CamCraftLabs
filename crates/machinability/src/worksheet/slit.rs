//! The slits of the Make it page (CamCraftLabs#1350): two flat upright walls that face each other
//! with nothing but air between them, above and below. Such a slit has no floor and no round corner,
//! so neither the pockets nor the corners say how thin the end mill must be.
//! Each two walls are tried over the piece where they lie opposite each other, however short it is
//! (CamCraftLabs#1412).
//! Provenance: our own geometry with rays through the triangles.

use super::route::ALIGN;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};

/// Lengths within this are the same, mm.
const SAME: f64 = 0.01;
/// The rays along the slit are this far apart, mm, and at most this many.
const STEP: f64 = 1.0;
const MOST: f64 = 200.0;
/// The rays run at this many heights: a wall can have a window.
const LEVELS: usize = 3;

/// How wide the slits along the tool `d` are, mm, the narrowest first. Both walls must be `own`
/// faces. A slit between two round walls is not found.
pub fn find(brep: &Brep, mesh: &Mesh, d: V, own: impl Fn(usize) -> bool) -> Vec<f64> {
    let upright = |f: &&Face| f.kind == "plane" && dot(f.normal, d).abs() < 1.0 - ALIGN;
    let walls = brep.faces.iter().filter(upright).filter(|f| own(f.id));
    let walls: Vec<&Face> = walls.collect();
    let mut out = Vec::new();
    for (i, a) in walls.iter().enumerate() {
        let facing = walls.iter().skip(i + 1);
        let facing = facing.filter(|b| dot(a.normal, b.normal) < -ALIGN);
        out.extend(facing.filter_map(|b| between(mesh, a, b, d)));
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < SAME);
    out
}

/// The least and the greatest level of the wall along `d`.
fn range(f: &Face, d: V) -> (f64, f64) {
    let levels = f.vertices.iter().map(|v| dot(*v, d));
    levels.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
}

/// The piece of the direction `d` that both walls have.
fn shared(a: &Face, b: &Face, d: V) -> Option<(f64, f64)> {
    let ((a0, a1), (b0, b1)) = (range(a, d), range(b, d));
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    (hi - lo > SAME).then_some((lo, hi))
}

/// The narrowest place between the walls `a` and `b` that is open above and below, mm.
fn between(mesh: &Mesh, a: &Face, b: &Face, d: V) -> Option<f64> {
    let n = a.normal;
    let middle = |f: &Face| {
        let (lo, hi) = range(f, n);
        (lo + hi) / 2.0
    };
    let (from, to) = (middle(a), middle(b));
    // The outer sides of a part look away from each other.
    if to - from <= SAME {
        return None;
    }
    let along = unit(cross(d, n));
    let ((x0, x1), (z0, z1)) = (shared(a, b, along)?, shared(a, b, d)?);
    let count = ((x1 - x0) / STEP).ceil().clamp(1.0, MOST) as usize;
    let at = |lo: f64, hi: f64, i: usize, n: usize| lo + (hi - lo) * (i as f64 + 0.5) / n as f64;
    let mut least: Option<f64> = None;
    for i in 0..count {
        let line = add(
            scale(along, at(x0, x1, i, count)),
            scale(n, (from + to) / 2.0),
        );
        for k in 0..LEVELS {
            let air = add(line, scale(d, at(z0, z1, k, LEVELS)));
            let wall = |dir: V, f: &Face| {
                let (gap, tri) = mesh.hit(air, dir)?;
                (mesh.tris.get(tri)?.face == f.id).then_some(gap)
            };
            let Some(wide) = wall(n, b).zip(wall(scale(n, -1.0), a)) else {
                continue;
            };
            if mesh.blocked(air, d) || mesh.blocked(air, scale(d, -1.0)) {
                continue;
            }
            let wide = wide.0 + wide.1;
            least = Some(least.map_or(wide, |x| x.min(wide)));
        }
    }
    least
}
