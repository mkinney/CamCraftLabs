//! Thin cylindrical walls: the wall of a tube or a boss, between a bore and the round outside around it.
//! Provenance: our own geometry (the radii of two faces with one axis, else rays from the bore wall into the material); the limits are rules of thumb (rules.json, settings).

use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, add, cross, dot, len, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f1, f2, faces_near, tr};
use crate::walls::samples_of;

/// A probe must find the round outside on at least this share of the bore wall probes.
const SHARE: f64 = 0.25;
/// A bore and a round outside have one axis when both ends of the bore lie no farther than this (mm)
/// from the axis of the outside. Their wall is then the difference of their radii: the rays run
/// between the flats of the mesh, which makes a wall of 1.00 mm read 0.99 (CamCraftLabs#1621).
const ONE_AXIS: f64 = 5e-3;
/// A wall this much under the limit (mm) still counts as the limit, as for a hole (hole_small.rs):
/// radii of a file in inches are rounded, and 1.00 mm comes out as 0.999998 (CamCraftLabs#1621).
const SLACK: f64 = 1e-3;

/// True when the axis of the bore `g` is that of the round face `outside` over the whole length of
/// the bore. Any point of the axis of `outside` as its origin gives the same answer.
fn one_axis(g: &CylGroup, outside: &Face) -> bool {
    let (Some(o), Some(axis)) = (outside.origin, outside.axis.map(unit)) else {
        return false;
    };
    [-0.5, 0.5].iter().all(|k| {
        let end = add(g.centre, scale(g.axis, k * g.depth));
        len(cross(sub(end, o), axis)) <= ONE_AXIS
    })
}

/// For each round bore: the thickness to a convex cylinder with a parallel axis (the outside of
/// the tube or boss), against `min_wall`, and the free height of that outside against `max_wall_ratio`.
pub fn thin(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    let mut out = Vec::new();
    for g in cyl::groups(brep).iter().filter(|g| g.is_hole()) {
        let mut all = 0usize;
        let mut ts: Vec<(f64, usize)> = Vec::new();
        for &face in &g.faces {
            for i in samples_of(acc, face) {
                all += 1;
                let sm = acc.samples[i];
                let o = add(sm.p, scale(sm.n, -1e-3));
                let Some((t, tri)) = mesh.hit(o, scale(sm.n, -1.0)) else {
                    continue;
                };
                let Some(other) = mesh.tris.get(tri).and_then(|x| brep.faces.get(x.face)) else {
                    continue;
                };
                let round = other.kind == "cylinder"
                    && other.concave == Some(false)
                    && other.radius.is_some_and(|r| r > g.radius)
                    && other.axis.is_some_and(|a| dot(a, g.axis).abs() > 0.9999);
                if round {
                    let exact = other.radius.filter(|_| one_axis(g, other));
                    let exact = exact.map(|r| r - g.radius);
                    ts.push((exact.unwrap_or(t + 1e-3), other.id));
                }
            }
        }
        if all == 0 || (ts.len() as f64) < SHARE * all as f64 {
            continue;
        }
        ts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let t = ts[ts.len() / 2].0;
        let mut outside: Vec<usize> = ts.iter().map(|x| x.1).collect();
        outside.sort_unstable();
        outside.dedup();
        let height = outside
            .iter()
            .filter_map(|&i| brep.faces.get(i))
            .map(|f| brep.extent(f, g.axis))
            .fold(0.0, f64::max)
            .min(g.depth);
        let tall = height > 0.0 && height / (t + SLACK) > s.max_wall_ratio;
        if t >= s.min_wall - SLACK && !tall {
            continue;
        }
        let (measure, limit) = if t < s.min_wall - SLACK {
            (
                tr!("tube.thin.measure", t = f2(t)),
                tr!("limit.mm", limit = s.min_wall),
            )
        } else {
            (
                tr!(
                    "tube.tall.measure",
                    height = f1(height),
                    t = f2(t),
                    ratio = f1(height / t)
                ),
                tr!("limit.ratio", limit = s.max_wall_ratio),
            )
        };
        let faces: Vec<usize> = g.faces.iter().copied().chain(outside).collect();
        out.push(hit(
            rules,
            HitSpec {
                rule: "MACH-THIN-CYL-WALL",
                severity: None,
                what: tr!(
                    "tube.what",
                    d = f1(2.0 * g.radius),
                    t = f2(t),
                    height = f1(height)
                ),
                detail: faces_near(&format!("{faces:?}"), &p3(g.centre)),
                measure: Some((measure, limit)),
                extra: String::new(),
                faces,
                at: g.centre,
            },
        ));
    }
    out
}
