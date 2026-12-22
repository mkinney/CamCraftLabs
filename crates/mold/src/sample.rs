//! Surface samples and the local thickness at each one: the inward ray to the other side, and
//! the largest ball inside the part that touches the surface there (found on the sample
//! points). The ray gives the wall; the ball tells a wall from a ray that runs along a rib or
//! across an edge, and measures thick sections.
//! Provenance: our own geometry; the ray test is machinability's.

use crate::topo::closest_on_triangle;
use machinability::geom::{Mesh, Sample, Tri, V, add, dot, len, sample_surface, scale, sub};
use std::collections::BTreeSet;

/// At most about this many samples; a large part gets a wider spacing.
pub const MAX_SAMPLES: f64 = 6000.0;
/// A ray counts as a wall measure when the ball is at least this share of it (our own choice:
/// along a rib or near an outside edge the ball is much smaller than the ray).
pub const WALL_BALL_SHARE: f64 = 0.5;
/// A ray counts as a wall measure only when the surface it meets faces back at it: the two
/// normals within about 45 degrees of opposite (our own choice; a ray that meets a side face
/// near an edge measures a wedge, not a wall).
pub const WALL_OPPOSITE: f64 = -0.7;

/// A ball that meets a side is moved at most this many times (our own choice).
const SETTLE: usize = 16;

pub struct Field {
    pub samples: Vec<Sample>,
    /// Inward ray: the distance to the other side and the face it meets.
    pub ray: Vec<Option<(f64, usize)>>,
    /// The dot product of the sample's normal with the normal where its ray meets the surface.
    pub facing: Vec<f64>,
    /// The outward normal where the ray meets the surface (zero when it meets none).
    pub back: Vec<V>,
    /// Diameter of the largest inside ball that touches the surface at the sample.
    pub ball: Vec<f64>,
    pub spacing: f64,
}

/// The spacing for a mesh: `spacing`, or wider so that the part gets about MAX_SAMPLES points.
pub fn spacing_for(mesh: &Mesh, spacing: f64) -> f64 {
    let area: f64 = mesh.tris.iter().map(|t| t.area).sum();
    spacing.max((area / MAX_SAMPLES).sqrt())
}

/// Samples of every face, at most one in each cube of side `s` for each face.
pub fn samples(mesh: &Mesh, s: f64) -> Vec<Sample> {
    let mut seen: BTreeSet<(usize, i64, i64, i64)> = BTreeSet::new();
    let cell = |x: f64| (x / s).floor() as i64;
    sample_surface(mesh, s / 2.0)
        .into_iter()
        .filter(|sm| seen.insert((sm.face, cell(sm.p[0]), cell(sm.p[1]), cell(sm.p[2]))))
        .collect()
}

impl Field {
    pub fn compute(mesh: &Mesh, spacing: f64) -> Field {
        let s = spacing_for(mesh, spacing);
        let samples = samples(mesh, s);
        let hits: Vec<Option<(f64, usize, V)>> = samples
            .iter()
            .map(|sm| {
                let o = add(sm.p, scale(sm.n, -1e-3));
                mesh.hit(o, scale(sm.n, -1.0)).and_then(|(t, k)| {
                    let tri = mesh.tris.get(k)?;
                    Some((t + 1e-3, tri.face, tri.n))
                })
            })
            .collect();
        let ray: Vec<Option<(f64, usize)>> =
            hits.iter().map(|h| h.map(|(t, f, _)| (t, f))).collect();
        let back: Vec<V> = hits
            .iter()
            .map(|h| h.map_or([0.0; 3], |(_, _, n)| n))
            .collect();
        let facing = samples
            .iter()
            .zip(&back)
            .map(|(sm, n)| dot(sm.n, *n))
            .collect();
        let ball = samples
            .iter()
            .zip(&ray)
            .map(|(sm, r)| {
                let cap = r.map(|(t, _)| t).unwrap_or(0.0);
                (2.0 * ball_radius(sm.p, sm.n, &samples)).min(cap)
            })
            .collect();
        Field {
            samples,
            ray,
            facing,
            back,
            ball,
            spacing: s,
        }
    }

    /// The wall thickness at sample `i`: the inward ray, when it meets a surface that faces
    /// back at it and the ball says it crosses a wall.
    pub fn wall(&self, i: usize) -> Option<f64> {
        let (t, _) = self.ray[i]?;
        (self.facing[i] <= WALL_OPPOSITE && self.ball[i] >= WALL_BALL_SHARE * t).then_some(t)
    }

    /// The section at sample `i`: the smaller of the ray and the ball.
    pub fn section(&self, i: usize) -> f64 {
        self.ray[i].map(|(t, _)| t.min(self.ball[i])).unwrap_or(0.0)
    }

    /// The nominal wall: the median of the wall measures (each sample stands for about the
    /// same area). None when no sample measures a wall.
    pub fn nominal(&self) -> Option<f64> {
        let mut w: Vec<f64> = (0..self.samples.len())
            .filter_map(|i| self.wall(i))
            .collect();
        if w.is_empty() {
            return None;
        }
        w.sort_by(f64::total_cmp);
        Some(w[w.len() / 2])
    }

    /// The indices of the samples of one face.
    pub fn of_face(&self, face: usize) -> Vec<usize> {
        (0..self.samples.len())
            .filter(|&i| self.samples[i].face == face)
            .collect()
    }
}

/// Radius of the largest ball inside the surface that touches it at `p` (outward normal `n`):
/// the ball through `p` with its centre at `p - r n` passes through a point `q` when
/// r = |p - q|^2 / (2 n . (p - q)); the smallest such r over the points behind the tangent
/// plane is the answer.
pub fn ball_radius(p: V, n: V, points: &[Sample]) -> f64 {
    let mut best = f64::MAX;
    for q in points {
        let d = sub(p, q.p);
        let w = dot(n, d);
        if w <= 1e-9 {
            continue;
        }
        let r = dot(d, d) / (2.0 * w);
        if r < best {
            best = r;
        }
    }
    best
}

/// True when a ball of diameter `d` fits inside the mesh under the skin at `p` (outward normal
/// `n`), moved along the skin by at most `reach`. In a narrow wall only the balls under its middle
/// fit, and the samples can lie on both sides of it: with a reach of one sample spacing the answer
/// does not depend on where they are. The sample points alone would let too large a ball pass, so
/// the mesh decides; they are only a quick first refusal. The ball may be up to 1 % of its radius
/// too large: the facets of a round face lie inside the round (our own choice).
pub fn ball_fits(mesh: &Mesh, points: &[Sample], (p, n): (V, V), d: f64, reach: f64) -> bool {
    let r = d / 2.0;
    let start = sub(p, scale(n, r));
    let settle = |nearest: &dyn Fn(V) -> Option<V>| {
        let mut c = start;
        for _ in 0..SETTLE {
            let away = sub(c, nearest(c)?);
            let gap = len(away);
            if gap >= 0.99 * r {
                return Some(c);
            }
            // Away from what it meets, along the skin only: the ball keeps its depth.
            let side = sub(away, scale(n, dot(away, n)));
            let share = dot(side, side);
            if share <= 1e-6 * r * r {
                return None;
            }
            c = add(c, scale(side, (r - gap) * gap / share));
            if dist(c, start) > reach {
                return None;
            }
        }
        None
    };
    let closest = |c: V, q: &mut dyn Iterator<Item = V>| {
        q.map(|q| (dist(c, q), q))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, q)| q)
    };
    if settle(&|c| closest(c, &mut points.iter().map(|s| s.p))).is_none() {
        return false;
    }
    let on = |c: V, t: &Tri| closest_on_triangle(c, t.a, t.b, t.c);
    let Some(c) = settle(&|c| closest(c, &mut mesh.tris.iter().map(|t| on(c, t)))) else {
        return false;
    };
    // A ball outside the part meets no skin either: the way to it must not cross one.
    let (way, far) = (sub(c, start), dist(c, start));
    far <= 1e-9
        || mesh
            .hit(start, scale(way, 1.0 / far))
            .is_none_or(|(t, _)| t > far)
}

/// Distance between two points.
pub fn dist(a: V, b: V) -> f64 {
    len(sub(a, b))
}
