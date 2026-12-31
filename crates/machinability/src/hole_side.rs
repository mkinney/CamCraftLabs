//! The side face nearest to a hole, for MACH-HOLE-EDGE (CamCraftLabs#612): which flat side faces
//! are beside the hole at any part of its depth and in any direction, and the thinnest web to them.
//! Provenance: our own geometry (sections of the mesh through the hole axis, rays in between).

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub, unit};
use crate::settings::Settings;
use std::collections::BTreeSet;

/// A side face is parallel to the hole axis within this (sine of the angle).
pub(crate) const PARALLEL: f64 = 0.02;
/// Hole centre closer to a side face than this many diameters: a note.
pub(crate) const EDGE_RATIO: f64 = 1.5;
/// The ray starts this far into the material from the hole wall.
const START: f64 = 1e-3;
/// A part of the depth, or of the hole wall around the axis, shorter than this (mm) is model
/// noise, not a web.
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

/// One hole and one flat side face: all that the measurement needs.
struct Beside<'a> {
    mesh: &'a Mesh,
    g: &'a CylGroup,
    face: usize,
    /// The part of the face normal across the axis (unit).
    out: V,
    /// The direction across the axis and `out`.
    side: V,
    /// Distance from the middle of the axis to the plane of the face along `out`.
    centre: f64,
    /// Change of that distance per mm along the axis: the face may lean by up to PARALLEL.
    lean: f64,
    /// Only a face nearer to the axis than this can give a finding.
    reach: f64,
}

/// The side face with the thinnest web that is worth a finding: web under `min_wall`, or the
/// centre under 1.5 x D from it. `floors` are the flat ends of the holes: the wall to one of them is
/// the wall between two holes, and that is measured there.
pub(crate) fn nearest_side(
    brep: &Brep,
    mesh: &Mesh,
    g: &CylGroup,
    s: &Settings,
    floors: &BTreeSet<usize>,
) -> Option<Side> {
    let reach = (g.radius + s.min_wall).max(EDGE_RATIO * 2.0 * g.radius) - 1e-6;
    let mut best: Option<Side> = None;
    let sides = brep.faces.iter().filter(|f| f.kind == "plane");
    for f in sides.filter(|f| !floors.contains(&f.id)) {
        let n = f.normal;
        let tilt = dot(n, g.axis);
        if (len(n) - 1.0).abs() > 1e-3 || tilt.abs() > PARALLEL {
            continue;
        }
        let Some(p) = f.vertices.first().copied().or(f.origin) else {
            continue;
        };
        let across = sub(n, scale(g.axis, tilt));
        let out = unit(across);
        let b = Beside {
            mesh,
            g,
            face: f.id,
            out,
            side: cross(g.axis, out),
            centre: dot(sub(p, g.centre), n) / len(across),
            lean: -tilt / len(across),
            reach,
        };
        // The face looks away from the hole, or it is too far away.
        let least = b.least();
        if b.centre <= START || least >= reach || best.is_some_and(|x| x.centre <= least) {
            continue;
        }
        if let Some(web) = b.web()
            && web + g.radius < reach
            && best.is_none_or(|x| web < x.web)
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

impl Beside<'_> {
    /// The smallest distance from the axis to the plane over the depth of the hole.
    fn least(&self) -> f64 {
        self.centre - self.lean.abs() * self.g.depth / 2.0
    }

    /// The web from the hole wall to the plane, at `angle` from `out` and at the depth `along`.
    fn web_at(&self, angle: f64, along: f64) -> f64 {
        (self.centre + along * self.lean) / angle.cos() - self.g.radius
    }

    /// The thinnest web from the hole wall to the face, over every direction and every part of the
    /// depth where the face is the first one beside the hole. `None` when it is so nowhere, or when
    /// its plane passes through the hole and the face meets the hole wall. The web grows with the
    /// angle, so the sectors nearest to the face normal come first.
    fn web(&self) -> Option<f64> {
        let near = self.near();
        let mut sectors: Vec<(f64, f64)> = self
            .angle_cuts(&near)
            .windows(2)
            .filter(|w| (w[1] - w[0]) * self.g.radius >= MIN_SLICE)
            .map(|w| {
                // The angle of the sector nearest to the face normal, and its middle.
                let first = if w[0] <= 0.0 && w[1] >= 0.0 {
                    0.0
                } else {
                    w[0].abs().min(w[1].abs())
                };
                (first, (w[0] + w[1]) / 2.0)
            })
            .collect();
        sectors.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best: Option<f64> = None;
        for (first, mid) in sectors {
            if best.is_some_and(|b| b <= self.least() / first.cos() - self.g.radius) {
                break;
            }
            let d = add(scale(self.out, mid.cos()), scale(self.side, mid.sin()));
            for w in depth_cuts(&near, self.g, d, self.reach).windows(2) {
                let along = (w[0] + w[1]) / 2.0;
                if w[1] - w[0] < MIN_SLICE || !self.is_first(d, along, self.web_at(mid, along)) {
                    continue;
                }
                let web = self.web_at(first, w[0]).min(self.web_at(first, w[1]));
                if web <= START && self.centre < self.g.radius {
                    return None;
                }
                let web = web.max(0.0);
                best = Some(best.map_or(web, |b| b.min(web)));
            }
        }
        best
    }

    /// True when the ray from the hole wall along `d`, at the depth `along`, meets the face first,
    /// after `web` mm.
    fn is_first(&self, d: V, along: f64, web: f64) -> bool {
        // A web of nothing: the hole breaks through the face (open at the side).
        if web <= 1e-6 {
            return false;
        }
        let o = add(
            add(self.g.centre, scale(self.g.axis, along)),
            scale(d, self.g.radius + START),
        );
        self.mesh.hit(o, d).is_some_and(|(t, tri)| {
            self.mesh.tris.get(tri).is_some_and(|x| x.face == self.face)
                && (t + START - web).abs() < 1e-3
        })
    }

    /// The triangles that can be beside the hole on the side of the face, without its own wall.
    fn near(&self) -> Vec<Tri> {
        let half = self.g.depth / 2.0;
        let apart = |p: &[V; 3], d: V, lo: f64, hi: f64| {
            p.iter().all(|v| dot(*v, d) < lo) || p.iter().all(|v| dot(*v, d) > hi)
        };
        self.mesh
            .tris
            .iter()
            .filter(|t| !self.g.faces.contains(&t.face))
            .filter(|t| {
                let p = [t.a, t.b, t.c].map(|v| sub(v, self.g.centre));
                !apart(&p, self.g.axis, -half - START, half + START)
                    && !apart(&p, self.out, 0.0, self.reach + START)
                    && !apart(&p, self.side, -self.reach, self.reach)
            })
            .copied()
            .collect()
    }

    /// The angles from `out` (sorted) where the faces beside the hole can change: the corners of
    /// the mesh, and the points where its edges pass an end of the hole. At the first and the last
    /// angle the plane of the face gets too far away for a finding.
    fn angle_cuts(&self, near: &[Tri]) -> Vec<f64> {
        let half = self.g.depth / 2.0;
        let limit = (self.least().max(0.0) / self.reach).min(1.0).acos();
        let mut cuts = vec![-limit, limit];
        let mut push = |p: V| cuts.push(dot(p, self.side).atan2(dot(p, self.out)));
        for t in near {
            let p = [t.a, t.b, t.c].map(|v| sub(v, self.g.centre));
            let z = p.map(|v| dot(v, self.g.axis));
            for i in 0..3 {
                let j = (i + 1) % 3;
                if z[i].abs() <= half + START {
                    push(p[i]);
                }
                for end in [-half, half] {
                    let (a, b) = (z[i] - end, z[j] - end);
                    if a * b < 0.0 {
                        push(add(p[i], scale(sub(p[j], p[i]), a / (a - b))));
                    }
                }
            }
        }
        cuts.retain(|a| a.abs() <= limit);
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| *a - *b < 1e-7);
        cuts
    }
}

/// The depths along the hole axis (from its middle, sorted, both ends of the hole included)
/// where the first face beside the hole in the direction `d` (across the axis) can change. Take the
/// section of the mesh with the plane through the axis and `d`: each triangle gives a line piece in
/// it. The faces of a solid meet only at edges, so between two neighbouring ends of these pieces
/// one ray along `d` answers for the whole part. Only pieces from the hole wall out to `reach`
/// count.
fn depth_cuts(near: &[Tri], g: &CylGroup, d: V, reach: f64) -> Vec<f64> {
    let half = g.depth / 2.0;
    let side = cross(g.axis, d);
    let mut cuts = vec![-half, half];
    for t in near {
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
                ends.push((dot(p[i], g.axis), dot(p[i], d)));
            } else if s[j].abs() > ON_PLANE && s[i] * s[j] < 0.0 {
                let q = add(p[i], scale(sub(p[j], p[i]), s[i] / (s[i] - s[j])));
                ends.push((dot(q, g.axis), dot(q, d)));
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
