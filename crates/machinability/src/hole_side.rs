//! The side face nearest to a hole, for MACH-HOLE-EDGE (CamCraftLabs#612): which flat side faces
//! are beside the hole at any part of its depth, and the thinnest web to them.
//! Provenance: our own geometry (a section of the mesh through the hole axis, rays in between).

use crate::brep::{Brep, Face};
use crate::cyl::CylGroup;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub};
use crate::settings::Settings;

/// A side face is parallel to the hole axis within this (sine of the angle).
pub(crate) const PARALLEL: f64 = 0.02;
/// Hole centre closer to a side face than this many diameters: a note.
pub(crate) const EDGE_RATIO: f64 = 1.5;
/// The ray starts this far into the material from the hole wall.
const START: f64 = 1e-3;
/// A part of the depth shorter than this (mm) is model noise, not a web.
const MIN_SLICE: f64 = 1e-3;
/// A point this near the section plane (mm) is on it.
const ON_PLANE: f64 = 1e-9;

/// The thinnest web of one hole to a side face: the web, the axis-to-face distance, the face.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Side {
    pub web: f64,
    pub centre: f64,
    pub face: usize,
}

/// The side face with the thinnest web that is worth a finding: web under `min_wall`, or the
/// centre under 1.5 x D from it.
pub(crate) fn nearest_side(brep: &Brep, mesh: &Mesh, g: &CylGroup, s: &Settings) -> Option<Side> {
    let worth =
        |web: f64| web < s.min_wall - 1e-6 || web + g.radius < EDGE_RATIO * 2.0 * g.radius - 1e-6;
    let mut best: Option<Side> = None;
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let n = f.normal;
        if (len(n) - 1.0).abs() > 1e-3 || dot(n, g.axis).abs() > PARALLEL {
            continue;
        }
        let Some(p) = f.vertices.first().copied().or(f.origin) else {
            continue;
        };
        let centre = dot(sub(p, g.centre), n);
        // The face may lean by up to PARALLEL: the web at the end of the hole where it is nearest.
        let least = centre - dot(n, g.axis).abs() * g.depth / 2.0 - g.radius;
        if !worth(least) || best.is_some_and(|b| b.web <= least) || !crosses_section(f, g) {
            continue;
        }
        if let Some(web) = web_beside(mesh, g, f, centre)
            && worth(web)
            && best.is_none_or(|b| web < b.web)
        {
            best = Some(Side {
                web,
                centre: web + g.radius,
                face: f.id,
            });
        }
    }
    best
}

/// True when the face has points on both sides of the plane through the hole axis and the face
/// normal (or on it): without them no ray from the hole along the normal can meet the face.
fn crosses_section(f: &Face, g: &CylGroup) -> bool {
    let side = cross(g.axis, f.normal);
    let (lo, hi) = f
        .vertices
        .iter()
        .map(|v| dot(sub(*v, g.centre), side))
        .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    lo <= ON_PLANE && hi >= -ON_PLANE
}

/// The thinnest web between the hole wall and the face `f`, over every part of the hole depth
/// where `f` is the first face beside the hole; `None` when it is so nowhere. `centre` is the
/// distance from the middle of the hole axis to the plane of `f`.
fn web_beside(mesh: &Mesh, g: &CylGroup, f: &Face, centre: f64) -> Option<f64> {
    let n = f.normal;
    let web_at = |along: f64| centre - along * dot(n, g.axis) - g.radius;
    let reach = web_at(-g.depth / 2.0).max(web_at(g.depth / 2.0)) + g.radius;
    let mut best: Option<f64> = None;
    for w in depth_cuts(mesh, g, n, reach).windows(2) {
        let mid = (w[0] + w[1]) / 2.0;
        // A web of nothing: the hole breaks through the face (open at the side).
        if w[1] - w[0] < MIN_SLICE || web_at(mid) <= 1e-6 {
            continue;
        }
        let o = add(
            add(g.centre, scale(g.axis, mid)),
            scale(n, g.radius + START),
        );
        let beside = mesh.hit(o, n).is_some_and(|(t, tri)| {
            mesh.tris.get(tri).is_some_and(|x| x.face == f.id)
                && (t + START - web_at(mid)).abs() < 1e-3
        });
        if beside {
            let web = web_at(w[0]).min(web_at(w[1])).max(0.0);
            best = Some(best.map_or(web, |b| b.min(web)));
        }
    }
    best
}

/// The depths along the hole axis (from its middle, sorted, both ends of the hole included)
/// where the first face beside the hole in the direction `n` can change. Take the section of the
/// mesh with the plane through the axis and `n`: each triangle gives a line piece in it. The faces
/// of a solid meet only at edges, so between two neighbouring ends of these pieces one ray along
/// `n` answers for the whole part. Only pieces from the hole wall out to `reach` count.
fn depth_cuts(mesh: &Mesh, g: &CylGroup, n: V, reach: f64) -> Vec<f64> {
    let half = g.depth / 2.0;
    let side = cross(g.axis, n);
    // Depth of the ray (along `n`, which may lean a little) that goes through a point.
    let c = dot(g.axis, n);
    let across = scale(sub(g.axis, scale(n, c)), 1.0 / (1.0 - c * c));
    let mut cuts = vec![-half, half];
    for t in &mesh.tris {
        let p = [t.a, t.b, t.c].map(|v| sub(v, g.centre));
        let s = p.map(|v| dot(v, side));
        if s.iter().all(|x| *x > ON_PLANE) || s.iter().all(|x| *x < -ON_PLANE) {
            continue;
        }
        // (depth, distance from the axis) of the ends of the line piece.
        let mut ends: Vec<(f64, f64)> = Vec::new();
        for i in 0..3 {
            let j = (i + 1) % 3;
            if s[i].abs() <= ON_PLANE {
                ends.push((dot(p[i], across), dot(p[i], n)));
            } else if s[j].abs() > ON_PLANE && s[i] * s[j] < 0.0 {
                let q = add(p[i], scale(sub(p[j], p[i]), s[i] / (s[i] - s[j])));
                ends.push((dot(q, across), dot(q, n)));
            }
        }
        if ends.iter().all(|e| e.1 < g.radius - START) || ends.iter().all(|e| e.1 > reach + START) {
            continue;
        }
        for (i, a) in ends.iter().enumerate() {
            cuts.push(a.0);
            // A piece that passes the hole wall: the rays start there.
            for b in ends.iter().skip(i + 1) {
                let (da, db) = (a.1 - g.radius, b.1 - g.radius);
                if da * db < 0.0 {
                    cuts.push(a.0 + (b.0 - a.0) * da / (da - db));
                }
            }
        }
    }
    cuts.retain(|a| (-half..=half).contains(a));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| *a - *b < 1e-7);
    cuts
}
