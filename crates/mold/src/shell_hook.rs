//! What holds a rigid body that is pulled off another one (CamCraftLabs#961): the places where the
//! body that stays reaches over the body that moves, and how far.
//! Provenance: our own geometry and ray casting.
//!
//! The body that moves along the pull runs into a point of the other one exactly when it lies
//! under that point, seen along the pull. The depth of a hook is how far such a point must go
//! sideways until nothing of the moving body is under it any more.

use crate::finished::TOUCH_MM;
use crate::shell_room::{LIFT_MM, climbing_room, room};
use machinability::geom::{Mesh, Sample, Tri, V, add, cross, dot, len, scale, sub, unit};
use serde::Serialize;
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// The ways to the side that are tried.
const SIDES: usize = 32;
/// The way to the side grows by this share of itself, and by no less than half of [`TOUCH_MM`].
const GROW: f64 = 0.1;
/// Halvings between the last covered place and the first free one.
const HALVINGS: usize = 12;
/// The points on the sides of a triangle are about this far apart, mm, and no more than so many.
const RIM_MM: f64 = 2.0;
const RIM_MOST: f64 = 16.0;
/// So far inside the triangle, mm, or halfway to its middle: nearer to the end of a groove that
/// narrows, the lifted point is already in its roof.
const IN_MM: f64 = 0.01;
/// One of these points is kept in each cube of this side, mm, or of this share of the body's length:
/// a fine mesh has far more sides than the answer needs.
const CUBE_MM: f64 = 0.5;
const CUBE_SHARE: f64 = 0.005;
/// The most points round the deepest one that are looked at again.
const CLOSE: usize = 400;

/// Where one body reaches over another.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hook {
    /// How far the farthest place must go sideways to come free, mm.
    pub depth_mm: f64,
    /// That place, on the body that stays.
    pub at: V,
    /// The faces of the moving body under the hook; the one under `at` comes first.
    pub faces: Vec<usize>,
    /// The surface of the staying body that is held, mm2.
    pub area_mm2: f64,
}

/// True when the moving body lies under `p`.
fn covered(moving: &Mesh, p: V, down: V) -> bool {
    moving.hit(p, down).is_some()
}

/// The least way to a side where nothing of the moving body is under the point, not longer than
/// `most`.
fn way(moving: &Mesh, p: V, down: V, side: V, most: f64) -> Option<f64> {
    let free = |r: f64| !covered(moving, add(p, scale(side, r)), down);
    let (mut held, mut r) = (0.0, TOUCH_MM);
    loop {
        // The last step ends at `most`, so that no free place before it is missed.
        r = r.min(most);
        if free(r) {
            for _ in 0..HALVINGS {
                let middle = (held + r) / 2.0;
                if free(middle) {
                    r = middle
                } else {
                    held = middle
                }
            }
            return Some(r);
        }
        if r >= most {
            return None;
        }
        held = r;
        r += (GROW * r).max(TOUCH_MM / 2.0);
    }
}

/// True when a point is free, within the mesh of the reader: most points of a drafted wall are.
fn loose(moving: &Mesh, p: V, down: V, sides: &[V]) -> bool {
    let near = |s: V| !covered(moving, add(p, scale(s, TOUCH_MM)), down);
    let mut sides = sides.iter();
    sides.any(|s| near(*s) && room(moving, p, *s) >= TOUCH_MM)
}

/// The way of `p` to the nearest free place, over all sides. The search ends at a way of `enough`
/// or less.
///
/// A way that climbs, or that goes through the moving body, counts only when it ends where the
/// staying body is, over or under the edge: else it leads through the outside of the moving body,
/// and what hangs on the staying body does not go there.
fn depth(moving: &Mesh, still: &Mesh, p: V, pull: V, sides: &[V], enough: f64) -> f64 {
    let down = scale(pull, -1.0);
    // Past the moving body every place is free.
    let past = 2.0 * len(sub(moving.hi, moving.lo)) + len(sub(p, moving.lo));
    let home = |s: V, r: f64| {
        // Just before the edge or just past it: the two bodies may end there together.
        let mut near = [r + TOUCH_MM, (r - TOUCH_MM).max(0.0)].into_iter();
        near.any(|r| {
            let q = add(p, scale(s, r));
            still.blocked(q, down) || still.blocked(q, pull)
        })
    };
    let least = |mut best: f64, room: &dyn Fn(V) -> f64, anywhere: bool| {
        for s in sides {
            if best <= enough {
                break;
            }
            let most = best.min(room(*s)).min(past);
            let r = way(moving, p, down, *s, most).filter(|r| anywhere || home(*s, *r));
            best = r.map_or(best, |r| r.min(best));
        }
        best
    };
    let open = least(f64::INFINITY, &|s| room(moving, p, s), true);
    let open = least(open, &|s| climbing_room(moving, p, s, pull), false);
    if open.is_finite() {
        return open;
    }
    // Every side is closed, as in a barb steeper than a ledge: then the way over its edge counts.
    let through = least(f64::INFINITY, &|_| past, false);
    if through.is_finite() {
        through
    } else {
        least(f64::INFINITY, &|_| past, true)
    }
}

/// Points on the sides of a triangle, a little inside it, with no surface of their own: the farthest
/// place of a flat hook is on a side.
fn rim(t: &Tri) -> impl Iterator<Item = Sample> {
    let middle = scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0);
    let sides = [(t.a, t.b), (t.b, t.c), (t.c, t.a)].into_iter();
    let along = sides.flat_map(|(a, b)| {
        let side = sub(b, a);
        let n = (len(side) / RIM_MM).ceil().clamp(1.0, RIM_MOST) as usize;
        (0..n).map(move |k| add(a, scale(side, k as f64 / n as f64)))
    });
    along.map(move |p| {
        let way = sub(middle, p);
        Sample {
            p: add(p, scale(way, (IN_MM / len(way)).min(0.5))),
            n: t.n,
            face: t.face,
            w: 0.0,
        }
    })
}

/// The [`rim`] points of the triangles that look against `pull`.
fn all_rims(still: &Mesh, pull: V) -> impl Iterator<Item = Sample> {
    let own = still.tris.iter().filter(move |t| dot(t.n, pull) < 0.0);
    own.flat_map(rim)
}

/// The side of the cubes for [`rims`], mm.
fn cube(still: &Mesh) -> f64 {
    (CUBE_SHARE * len(sub(still.hi, still.lo))).max(CUBE_MM)
}

/// One of [`all_rims`] in each cube.
fn rims(still: &Mesh, pull: V) -> impl Iterator<Item = Sample> {
    let cube = cube(still);
    let mut seen: BTreeSet<[i64; 3]> = BTreeSet::new();
    all_rims(still, pull).filter(move |s| seen.insert(s.p.map(|x| (x / cube).floor() as i64)))
}

/// The face of the moving body right under `p`.
fn face_under(moving: &Mesh, p: V, pull: V) -> Option<usize> {
    let (_, i) = moving.hit(add(p, scale(pull, TOUCH_MM)), scale(pull, -1.0))?;
    moving.tris.get(i).map(|t| t.face)
}

/// The ways to the side, square to `pull`.
fn sides(pull: V) -> Vec<V> {
    let axis = if pull[0].abs() < 0.6 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(pull, axis));
    let v = cross(pull, u);
    (0..SIDES)
        .map(|k| TAU * k as f64 / SIDES as f64)
        .map(|a| add(scale(u, a.cos()), scale(v, a.sin())))
        .collect()
}

/// The point over `s` when the moving body, on its way along `pull`, is held there.
fn held(moving: &Mesh, s: &Sample, pull: V, sides: &[V]) -> Option<V> {
    let (p, down) = (add(s.p, scale(pull, LIFT_MM)), scale(pull, -1.0));
    let under = dot(s.n, pull) < -1e-6 && covered(moving, p, down);
    (under && !loose(moving, p, down, sides)).then_some(p)
}

/// The surface of the staying body, of the points on it, that holds the body `moving`, mm2.
pub fn held_area(moving: &Mesh, still: &[Sample], pull: V) -> f64 {
    let sides = sides(pull);
    let all = still.iter();
    let all = all.filter(|s| held(moving, s, pull, &sides).is_some());
    all.map(|s| s.w).sum()
}

/// What of the body `still`, with the points on it, holds the body `moving` along `pull`. A hook of
/// [`TOUCH_MM`] or less is not told from the meshes and gives None.
pub fn hook(moving: &Mesh, still: (&Mesh, &[Sample]), pull: V) -> Option<Hook> {
    let sides = sides(pull);
    let mut area = 0.0;
    let mut deepest: Option<(f64, V, Option<usize>)> = None;
    let mut faces: BTreeSet<usize> = BTreeSet::new();
    let points = still.1.iter().copied();
    for s in points.chain(rims(still.0, pull)) {
        let Some(p) = held(moving, &s, pull, &sides) else {
            continue;
        };
        area += s.w;
        let face = face_under(moving, p, pull);
        faces.extend(face);
        let most = deepest.map_or(0.0, |(d, ..)| d);
        let d = depth(moving, still.0, p, pull, &sides, most);
        if d > most {
            deepest = Some((d, s.p, face));
        }
    }
    // The corner that reaches farthest may share its cube with a point that was kept instead.
    if let Some((_, at, _)) = deepest {
        let near = 2.0 * cube(still.0);
        let close = all_rims(still.0, pull).filter(|s| len(sub(s.p, at)) < near);
        for s in close.take(CLOSE) {
            let most = deepest.map_or(0.0, |(d, ..)| d);
            let Some(p) = held(moving, &s, pull, &sides) else {
                continue;
            };
            let d = depth(moving, still.0, p, pull, &sides, most);
            if d > most {
                deepest = Some((d, s.p, face_under(moving, p, pull)));
            }
        }
    }
    let (depth_mm, at, first) = deepest.filter(|(d, ..)| *d > TOUCH_MM)?;
    let rest = faces.into_iter().filter(|f| Some(*f) != first);
    Some(Hook {
        depth_mm,
        at,
        faces: first.into_iter().chain(rest).collect(),
        area_mm2: area,
    })
}
