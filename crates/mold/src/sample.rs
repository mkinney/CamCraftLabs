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
    spacing_at(mesh, spacing, MAX_SAMPLES)
}

/// `spacing`, or wider so that the part gets about `count` points.
pub(crate) fn spacing_at(mesh: &Mesh, spacing: f64, count: f64) -> f64 {
    let area: f64 = mesh.tris.iter().map(|t| t.area).sum();
    spacing.max((area / count).sqrt())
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
        let all = samples.clone();
        Field::measure(mesh, samples, s, |sm, _| ball_radius(sm.p, sm.n, &all))
    }

    /// The measures at `samples`, which are `spacing` mm apart.
    /// `ball` gives the radius of the largest inside ball at a sample; one wider than the ray,
    /// its second argument, may come out as any wider value.
    pub(crate) fn measure(
        mesh: &Mesh,
        samples: Vec<Sample>,
        spacing: f64,
        ball: impl Fn(&Sample, f64) -> f64,
    ) -> Field {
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
                (2.0 * ball(sm, cap)).min(cap)
            })
            .collect();
        Field {
            samples,
            ray,
            facing,
            back,
            ball,
            spacing,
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
pub fn ball_radius<'a>(p: V, n: V, points: impl IntoIterator<Item = &'a Sample>) -> f64 {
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

/// True when the ball of diameter `d` that touches the surface at `p` (outward normal `n`) from
/// inside meets no triangle of the mesh. [`ball_radius`] knows only the sample points, so wide
/// samples give too large a ball; this does not depend on them. The ball may be up to 1 % of its
/// radius too large: the facets of a round face lie inside the round (our own choice).
pub fn ball_fits(mesh: &Mesh, p: V, n: V, d: f64) -> bool {
    let r = d / 2.0;
    let centre = sub(p, scale(n, r));
    mesh.tris
        .iter()
        .all(|t| dist(centre, closest_on_triangle(centre, t.a, t.b, t.c)) >= 0.99 * r)
}

/// A ball that meets a side is moved at most this many times (our own choice).
const SETTLE: usize = 16;

/// True when the ball of diameter `d` that touches the surface at `p` (outward normal `n`) from
/// inside fits, or fits after it was moved along the skin by at most `reach`: the centre keeps
/// its depth `d / 2` below the skin and steps away from what it meets, so a ball that a narrow
/// edge keeps out of its own samples can still sit under a taper beside them (CamCraftLabs#1053).
/// A ball outside the part meets no skin either: the way to it, from `p` down to its depth and
/// then along the skin, must not cross one. The sample points do not decide here, the mesh does.
/// Returns the centre the ball fits at.
pub fn ball_fits_slid(mesh: &Mesh, p: V, n: V, d: f64, reach: f64) -> Option<V> {
    let r = d / 2.0;
    let start = sub(p, scale(n, r));
    // A wall thinner than the ball's radius puts the centre past its far skin.
    let under = add(p, scale(n, -1e-3));
    if mesh
        .hit(under, scale(n, -1.0))
        .is_some_and(|(t, _)| t + 1e-3 < r)
    {
        return None;
    }
    let mut c = start;
    // The triangle the ball met last, often the nearest again (CamCraftLabs#1063).
    let mut last: Option<usize> = None;
    for _ in 0..SETTLE {
        // The nearest triangle that the ball meets, the first of equal ones, from the mesh's
        // index of boxes; none when the ball fits here (or the mesh has no skin at all). A
        // triangle whose plane is farther than the nearest so far is not nearer.
        let gap_to = |t: &Tri, most: f64| {
            let (a, n) = (t.a, t.n);
            let plane = (c[0] - a[0]) * n[0] + (c[1] - a[1]) * n[1] + (c[2] - a[2]) * n[2];
            if plane.abs() > most + 1e-9 {
                f64::INFINITY
            } else {
                dist(c, closest_on_triangle(c, t.a, t.b, t.c))
            }
        };
        let meets = mesh
            .nearest(c, 0.99 * r, last, gap_to)
            .and_then(|(k, gap)| {
                last = Some(k);
                let t = mesh.tris.get(k)?;
                Some((closest_on_triangle(c, t.a, t.b, t.c), gap))
            });
        let Some((q, gap)) = meets else {
            let (way, far) = (sub(c, start), dist(c, start));
            return if far <= 1e-9
                || mesh
                    .hit(start, scale(way, 1.0 / far))
                    .is_none_or(|(t, _)| t > far)
            {
                Some(c)
            } else {
                None
            };
        };
        // Away from what it meets, along the skin only: the ball keeps its depth.
        let away = sub(c, q);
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
}

/// Distance between two points.
pub fn dist(a: V, b: V) -> f64 {
    len(sub(a, b))
}
