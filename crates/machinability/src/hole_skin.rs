//! The wall between a hole and a face that the hole itself opens on and that is not square to it, for
//! example a cross hole near the skin of a bar (MACH-HOLE-EDGE, CamCraftLabs#1618).
//! At the mouth the wall runs out to nothing, as each hole in such a face does. So the wall counts
//! where it is square to both surfaces (at each depth the thinnest place round the hole, and of these
//! the thickest along it), and at each end of a part of the hole that is not that mouth: a floor, a
//! step, the start of a drill point, its tip, or a mouth in another face.
//! Provenance: our own geometry (golden section search, a textbook method).

use crate::brep::Face;
use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::hole_stack::{Section, Stack};
use crate::hole_surface::Surface;
use crate::hole_wall::{Found, MEET, MESH, OPENS, Part, SLACK, UPRIGHT, Wall};
use crate::hole_wall_cell::golden;
use std::f64::consts::TAU;

/// The depths and the directions that are tried. An even number of depths leaves out the middle, where
/// a ray can run along an edge of the mesh.
const DEPTHS: usize = 18;
const ROUND: usize = 48;
/// The thickest place is inside the hole when it is this share of the depth from both ends.
const WITHIN: f64 = 0.02;
/// Two parts of a hole meet when their ends are this near (mm).
const JOINT: f64 = 2e-2;
/// The wall of a hole turns inwards at a joint when its slope falls by more than this.
const TURNS: f64 = 1e-2;

/// The face as it is measured: exactly, or on its mesh.
#[derive(Clone, Copy)]
enum Skin {
    Flat(V, V),
    Round(Surface),
    Mesh,
}

impl Skin {
    fn off(&self, p: V) -> f64 {
        match self {
            Skin::Flat(o, n) => dot(sub(*o, p), *n),
            Skin::Round(s) => s.off(p).unwrap_or(f64::MAX),
            Skin::Mesh => f64::MAX,
        }
    }

    fn foot(&self, p: V) -> Option<(V, V)> {
        match self {
            Skin::Flat(_, n) => Some((add(p, scale(*n, self.off(p))), *n)),
            Skin::Round(s) => s.foot(p),
            Skin::Mesh => None,
        }
    }
}

/// One part of the hole beside the face.
struct Place<'a> {
    hole: &'a Stack,
    s: &'a Section,
    f: &'a Face,
    on: Skin,
    /// A wall from this on is thick enough.
    limit: f64,
}

impl Part<'_> {
    /// The hole opens on the face at an angle, so that the wall to it changes along the hole: a round
    /// face that is not along the hole, or a flat one that leans.
    pub(crate) fn crosses(&self, hole: &Stack, f: &Face) -> bool {
        match self.surface(f) {
            Some(Surface::Flat) => dot(f.normal, hole.axis).abs() > UPRIGHT,
            Some(Surface::Round { axis, .. }) => dot(axis, hole.axis).abs() < 1.0 - 1e-4,
            None => true,
        }
    }

    /// The wall to a face that these parts of the hole open on, or that others next to them do.
    pub(crate) fn skin<'s>(
        &self,
        hole: &Stack,
        sections: impl Iterator<Item = &'s Section>,
        f: &Face,
    ) -> Found {
        let on = match (self.surface(f), f.vertices.first()) {
            (Some(Surface::Flat), Some(o)) => Skin::Flat(*o, f.normal),
            (Some(round), _) => Skin::Round(round),
            _ => Skin::Mesh,
        };
        let exact = !matches!(on, Skin::Mesh);
        let limit = self.min_wall + if exact { -SLACK } else { MESH };
        let mut found = Found::default();
        for s in sections {
            let place = Place {
                hole,
                s,
                f,
                on,
                limit,
            };
            let walls = self
                .thickest(&place)
                .into_iter()
                .chain(self.at_ends(&place));
            for web in walls.filter(|w| *w > MEET && *w < limit) {
                found.add(Wall { web, face: f.id }, exact);
            }
        }
        found
    }

    /// The thickest of the thinnest walls along one part of the hole, when it is inside it.
    fn thickest(&self, x: &Place) -> Option<f64> {
        let [lo, hi] = x.s.less(MEET).t;
        let step = (hi - lo) / (DEPTHS - 1) as f64;
        let at = |t: f64| self.thinnest(x, t, None);
        let all = (0..DEPTHS).map(|i| lo + i as f64 * step);
        let all = all.filter_map(|t| Some((t, at(t)?)));
        let (t, web) = all.max_by(|a, b| a.1.total_cmp(&b.1))?;
        if web >= x.limit {
            return None;
        }
        let (best, _) = golden((t - step).max(lo), (t + step).min(hi), |t| {
            at(t).map_or(f64::MAX, |w| -w)
        });
        let found = at(best).map(|w| (best, w)).filter(|b| b.1 >= web);
        let (t, web) = found.unwrap_or((t, web));
        let within = |end: f64| (t - end).abs() > WITHIN * (hi - lo);
        (within(x.s.t[0]) && within(x.s.t[1])).then_some(web)
    }

    /// The walls at the ends of a part of the hole. Where the hole goes on with the same radius and
    /// does not turn inwards the next part has the wall; at the mouth in this face there is none.
    fn at_ends(&self, x: &Place) -> Vec<f64> {
        let less = x.s.less(MEET);
        let mut out = Vec::new();
        for (k, t) in less.t.into_iter().enumerate() {
            if goes_on(x.hole, x.s, k).is_some() {
                continue;
            }
            let ahead = scale(x.hole.axis, if k == 0 { -1.0 } else { 1.0 });
            // Behind a closed end no mouth is ahead: each wall counts there.
            let closed = self.is_closed(x.hole, x.s, k).then_some(ahead);
            out.extend(self.thinnest(x, t, closed));
            if let (Skin::Mesh, Some(ahead)) = (x.on, closed) {
                out.extend(self.ahead(x, t, ahead));
            }
        }
        out
    }

    /// The part of the hole ends there at a floor or a step, or it closes: a drill point, a tip.
    fn is_closed(&self, hole: &Stack, s: &Section, k: usize) -> bool {
        let end = s.t[k];
        let met = hole.met.get(s.wall).into_iter().flatten();
        let mut level = met
            .filter_map(|f| self.brep.faces.get(*f))
            .filter(|f| f.kind == "plane" && dot(f.normal, hole.axis).abs() > 0.9999);
        let inwards = if k == 0 { 1.0 } else { -1.0 };
        // A floor or a step looks into the hole; the face of a mouth looks out of it.
        level.any(|f| {
            let on = f.vertices.first().map(|p| hole.depth(*p));
            on.is_some_and(|t| (t - end).abs() < 1e-2) && inwards * dot(f.normal, hole.axis) > 0.0
        }) || s.r[k] < JOINT
            || turns_in(hole, s, k)
    }

    /// The thinnest wall round the hole at the depth `t`: a value from `limit` on when it is thick
    /// there, `None` when the face is not beside the hole there or only the mouth is.
    fn thinnest(&self, x: &Place, t: f64, closed: Option<V>) -> Option<f64> {
        let (u, v) = crate::sizes::square_to(x.hole.axis);
        let out = |a: f64| add(scale(u, a.cos()), scale(v, a.sin()));
        let on_wall = |a: f64| {
            let wedge = x.hole.wedge.map(|w| w.bounds);
            wedge.is_none_or(|w| w.iter().all(|n| dot(out(a), *n) >= 0.0))
        };
        let from = |a: f64| x.hole.point(t, x.s.radius(t), out(a));
        // The face leans too much towards the mouth: there it is where the hole comes in.
        let counts = |n: V| match closed {
            Some(ahead) => -dot(n, ahead) < OPENS,
            None => dot(n, x.hole.axis).abs() < OPENS,
        };
        let step = TAU / ROUND as f64;
        let angles = (0..ROUND).map(|i| i as f64 * step).filter(|a| on_wall(*a));
        if matches!(x.on, Skin::Mesh) {
            let ray = |a: f64| self.first(x, from(a), out(a), &counts);
            return angles.filter_map(ray).min_by(f64::total_cmp);
        }
        let off = |a: f64| x.on.off(from(a));
        let mut all: Vec<(f64, f64)> = angles.map(|a| (off(a), a)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let least = all.first()?.1;
        let best = golden(least - step, least + step, off);
        if best.1 <= MEET {
            // The hole is out of the face at this depth: that is its mouth.
            return None;
        }
        // The nearest place of the surface can be off the face: then the next one counts. Where the face
        // is there and hidden another one is nearer, and that one is measured.
        for (web, a) in std::iter::once((best.1, best.0)).chain(all) {
            let Some((to, n)) = x.on.foot(from(a)).filter(|(_, n)| counts(*n)) else {
                continue;
            };
            if self.is_there(x.f, to, n) {
                let seen = self.passes(x.hole, [from(a), to], web, |g| g == x.f.id);
                return seen.then_some(web);
            }
            // At the rim of the mouth in this face the wall is thinner than the mesh is exact.
            if closed.is_none() && x.hole.holds(to, MESH) {
                return None;
            }
        }
        None
    }

    /// The face is there at this place of its surface: the mesh is no more than its error away.
    fn is_there(&self, f: &Face, at: V, n: V) -> bool {
        let on = |i: usize| self.mesh.tris.get(i).is_some_and(|x| x.face == f.id);
        let (u, v) = crate::sizes::square_to(n);
        // A ray to an edge of the mesh can pass beside it: a second one does not.
        let beside = [[0.0; 3], add(scale(u, 1.3e-3), scale(v, 0.7e-3))];
        beside.into_iter().any(|by| {
            let o = add(add(at, by), scale(n, 2.0 * MESH));
            let hit = self.mesh.hit(o, scale(n, -1.0));
            hit.is_some_and(|(t, i)| t < 4.0 * MESH && on(i))
        })
    }

    /// The way from a place on the wall of the hole along `d` to the face, on the mesh.
    fn first(&self, x: &Place, o: V, d: V, counts: &dyn Fn(V) -> bool) -> Option<f64> {
        let r = len(x.hole.across(o));
        let mut start = sub(o, scale(d, (0.02 * r + MEET).min(r.max(2.0 * MEET) / 2.0)));
        for _ in 0..4 {
            let (t, tri) = self.mesh.hit(start, d)?;
            let tri = self.mesh.tris.get(tri)?;
            start = add(start, scale(d, t + 1e-7));
            if tri.face == x.f.id && dot(tri.n, d) > 0.0 {
                return counts(tri.n).then(|| dot(sub(start, o), d).max(0.0));
            }
            if !x.hole.faces.contains(&tri.face) && !x.hole.floors.contains(&tri.face) {
                return None;
            }
        }
        None
    }

    /// The way ahead from a closed end to a face that is measured on its mesh.
    fn ahead(&self, x: &Place, t: f64, ahead: V) -> Option<f64> {
        let (u, v) = crate::sizes::square_to(x.hole.axis);
        let r = x.s.radius(t);
        let ways = (0..ROUND).step_by(4).flat_map(|i| {
            let a = i as f64 * TAU / ROUND as f64;
            let out = add(scale(u, a.cos()), scale(v, a.sin()));
            let lean = |k: f64| unit(add(out, scale(ahead, k)));
            let rim = x.hole.point(t, r, out);
            [
                (rim, ahead),
                (rim, lean(0.5)),
                (rim, lean(1.0)),
                (rim, lean(2.0)),
            ]
        });
        let middle = (x.hole.point(t, 0.0, u), ahead);
        ways.chain([middle])
            .filter_map(|(o, d)| self.first(x, o, d, &|_| true))
            .min_by(f64::total_cmp)
    }
}

/// The slope of the wall from its end `from` on: the change of the radius along the hole.
fn slope(s: &Section, from: usize) -> f64 {
    (s.r[1 - from] - s.r[from]) / (s.t[1] - s.t[0]).max(1e-9)
}

/// The part of the hole that goes on over the end `k` of `s` with the same radius. It can start before
/// that end: the halves of a cone in an inclined face are not equally long.
fn next<'a>(hole: &'a Stack, s: &Section, k: usize) -> Option<&'a Section> {
    let away = if k == 0 { -1.0 } else { 1.0 };
    hole.sections.iter().find(|q| {
        let beyond = away * (q.t[k] - s.t[k]) > 0.0;
        let starts = away * (q.t[1 - k] - s.t[k]) < JOINT;
        beyond && starts && (q.radius(s.t[k]) - s.r[k]).abs() < JOINT
    })
}

/// The hole gets narrower from there on, and faster than before: a drill point, a cone step.
fn turns_in(hole: &Stack, s: &Section, k: usize) -> bool {
    let on = next(hole, s, k).map(|q| slope(q, 1 - k));
    on.is_some_and(|on| on < -TURNS && on - slope(s, 1 - k) < -TURNS)
}

/// The part that the hole goes on with there, with the same radius and not turned inwards.
pub(crate) fn goes_on<'a>(hole: &'a Stack, s: &Section, k: usize) -> Option<&'a Section> {
    next(hole, s, k).filter(|_| !turns_in(hole, s, k))
}
