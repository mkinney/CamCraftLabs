//! The way of the feed (CamCraftLabs#1406): from a thick place with no feeder on it to the places
//! where a feeder can stand, the way through the metal whose narrowest place is the widest. When
//! that place is narrower than the thick one, it freezes first and cuts the feed off. The voxels
//! only find the way; its thickness is measured on the mesh, because a wall of one voxel reads
//! as two there, and one of three as four.
//! Provenance: our own geometry (a widest-path search on the voxels of `voxels`); that a casting
//! has to freeze towards its feeder is in Wikipedia, Riser (casting), Theory
//! (https://en.wikipedia.org/wiki/Riser_(casting)).

use crate::cast::Feeder;
use crate::mesh::frame;
use crate::topo::closest_on_triangle;
use crate::voxels::{Grid, Item, offsets};
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};
use std::collections::BinaryHeap;
use std::f64::consts::PI;

/// The least reading of the narrowest place, in voxels, for a way that is told: it stands for
/// three voxels across. In a thinner wall the voxels cannot tell one way from another.
const LEAST: f64 = 4.0;
/// The way is said to narrow when its narrowest place is under this share of the thick section,
/// and never to get thinner from `SAME` on (our own choice). Between the two nothing is said.
pub(crate) const NARROW: f64 = 0.8;
const SAME: f64 = 0.95;
/// The metal is measured at least this often along a way, in mm, so that a neck of this height or
/// more is not stepped over, wherever it is (review of CamCraftLabs#1427).
const STEP: f64 = 0.5;
/// How far under the top of a feeder's place the measuring ends, in mm.
const UNDER: f64 = 1e-3;

/// The best way from a thick place to a feeder.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Where the feeder stands.
    pub feeder: V,
    /// The narrowest place on the way and its thickness in mm; None when the way never gets
    /// thinner than the thick place.
    pub neck: Option<(V, f64)>,
}

/// The voxel at `p`, or the nearest one within two voxels.
pub(crate) fn voxel(g: &Grid, p: V) -> Option<usize> {
    g.at(p).or_else(|| {
        g.nearest(p)
            .filter(|(_, d)| *d <= 2.0 * g.h)
            .map(|(id, _)| id)
    })
}

/// The thickness of the metal at `p`, a point inside: straight across from the nearest surface.
fn across(mesh: &Mesh, p: V) -> Option<f64> {
    let (i, near) = mesh.nearest(p, f64::INFINITY, None, |t, _| {
        len(sub(p, closest_on_triangle(p, t.a, t.b, t.c)))
    })?;
    let t = mesh.tris.get(i)?;
    let inward = if near > 1e-6 {
        scale(sub(p, closest_on_triangle(p, t.a, t.b, t.c)), 1.0 / near)
    } else {
        scale(t.n, -1.0)
    };
    mesh.hit(p, inward).map(|(far, _)| near + far)
}

/// The thickness of the metal at `p` square to `pull`: across from the nearest side. On the way
/// straight up to a top, [`across`] would read the metal under that top and not the neck below it.
fn beside(mesh: &Mesh, p: V, pull: V) -> Option<f64> {
    const HALF: usize = 12;
    let (u, v, _) = frame(pull).ok()?;
    let far = |k: usize| {
        let (s, c) = (PI * k as f64 / HALF as f64).sin_cos();
        mesh.hit(p, add(scale(u, c), scale(v, s))).map(|(d, _)| d)
    };
    let all: Vec<f64> = (0..2 * HALF).map(far).collect::<Option<_>>()?;
    let across = |k: usize| (all[k], all[k] + all[(k + HALF) % (2 * HALF)]);
    let nearest = (0..2 * HALF)
        .map(across)
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    Some(nearest.1)
}

/// True when the surface lies between `a` and `b`, such as a slit thinner than the voxels.
pub(crate) fn parted(mesh: &Mesh, a: V, b: V) -> bool {
    let d = sub(b, a);
    let l = len(d);
    l > 0.0 && mesh.hit(a, scale(d, 1.0 / l)).is_some_and(|(t, _)| t < l)
}

/// The places from `a` to `b`, both too, at least every `STEP` mm.
fn places(a: V, b: V) -> impl DoubleEndedIterator<Item = V> {
    let d = sub(b, a);
    let n = (len(d) / STEP).ceil().max(1.0) as u32;
    (0..=n).map(move |k| add(a, scale(d, f64::from(k) / f64::from(n))))
}

/// The narrowest place from `a` to `b` and its thickness.
pub(crate) fn narrowest(mesh: &Mesh, a: V, b: V) -> Option<(V, f64)> {
    let mut least: Option<(V, f64)> = None;
    for p in places(a, b) {
        let thick = across(mesh, p)?;
        if least.is_none_or(|(_, t)| thick < t - 1e-6) {
            least = Some((p, thick));
        }
    }
    least
}

/// The narrowest neck on the way straight up from `a` to just under the top `top`: a place with
/// wider metal above it. A top with rounded edges only gets narrower up to its end, and is none.
/// The outer None: the metal could not be measured.
fn neck_below(mesh: &Mesh, a: V, top: V, pull: V) -> Option<Option<(V, f64)>> {
    let (mut wide, mut least) = (0.0_f64, None);
    for p in places(a, sub(top, scale(pull, UNDER))).rev() {
        let thick = beside(mesh, p, pull)?;
        if thick < SAME * wide && least.is_none_or(|(_, t)| thick < t - 1e-6) {
            least = Some((p, thick));
        }
        wide = wide.max(thick);
    }
    Some(least)
}

/// For each voxel, the reading at the narrowest place of the widest way to it from `start`.
fn widest(g: &Grid, start: usize) -> Vec<f64> {
    let offs = offsets();
    let mut best = vec![0.0; g.len()];
    best[start] = g.thickness(start);
    let mut heap = BinaryHeap::from([Item(-best[start], start)]);
    while let Some(Item(wide, id)) = heap.pop() {
        if -wide < best[id] {
            continue;
        }
        for (j, _) in g.neighbours(id, &offs) {
            let next = best[id].min(g.thickness(j));
            if next > best[j] {
                best[j] = next;
                heap.push(Item(-next, j));
            }
        }
    }
    best
}

/// The voxels from `end` back to `start` on the way that reads at least `least` everywhere and
/// keeps to the thickest metal: many ways are as wide as the widest, and one that strays beside
/// it would name a thin place that the feed need not pass.
fn through(g: &Grid, start: usize, end: usize, least: f64) -> Option<Vec<usize>> {
    let offs = offsets();
    let mut cost = vec![(f64::INFINITY, start); g.len()];
    cost[start].0 = 0.0;
    let mut heap = BinaryHeap::from([Item(0.0, start)]);
    while let Some(Item(c, id)) = heap.pop() {
        if id == end {
            break;
        }
        if c > cost[id].0 {
            continue;
        }
        for (j, step) in g.neighbours(id, &offs) {
            let t = g.thickness(j);
            let next = c + step / (t * t);
            if t >= least && next < cost[j].0 {
                cost[j] = (next, id);
                heap.push(Item(next, j));
            }
        }
    }
    let mut out = vec![end];
    let mut id = end;
    while id != start {
        if cost[id].0.is_infinite() {
            return None;
        }
        id = cost[id].1;
        out.push(id);
    }
    Some(out)
}

/// The free top straight above `heart`, when the metal on the way up to it is nowhere narrower than
/// `NARROW` of the thick place's `section`, such as the top of a boss: a feeder can stand there,
/// whatever the rest of the part is like (CamCraftLabs#1424). Measured on the mesh, so it needs no
/// voxels. `SAME` would be too strict: on a coarse mesh of a round boss the section reads some per
/// cent too thick.
pub fn own_top(mesh: &Mesh, (heart, section): (V, f64), pull: V) -> Option<V> {
    let (up, i) = mesh.hit(heart, pull)?;
    let top = add(heart, scale(pull, up));
    let looks_up = dot(mesh.tris.get(i)?.n, pull) >= 0.99;
    if !looks_up || mesh.blocked(add(top, scale(pull, 1e-3)), pull) {
        return None;
    }
    let keeps = |(_, thick): (V, f64)| thick >= NARROW * section;
    let below = sub(top, scale(pull, up.min(UNDER)));
    let whole = keeps(narrowest(mesh, heart, below)?);
    (whole && neck_below(mesh, heart, top, pull)?.is_none_or(keeps)).then_some(top)
}

/// The best way from `heart`, a point in the middle of a thick place of `section` mm, to one of
/// `feeders`. None when no way is found, when the voxels are too coarse to find it, or when it is
/// only a little thinner than the thick place.
pub fn way(
    (g, mesh): (&Grid, &Mesh),
    (heart, section): (V, f64),
    feeders: &[Feeder],
    pull: V,
) -> Option<Way> {
    let start = voxel(g, heart)?;
    let best = widest(g, start);
    let (feeder, end) = feeders
        .iter()
        .filter_map(|f| {
            // The middle of the section that the feeder stands on.
            let inside = sub(f.at, scale(pull, f.section / 2.0));
            Some((f.at, voxel(g, inside)?))
        })
        .max_by(|a, b| best[a.1].total_cmp(&best[b.1]))?;
    if best[end] < LEAST * g.h - 1e-9 {
        return None;
    }
    let on_way = through(g, start, end, best[end])?;
    // From the feeder down to the middle of its section, too: a neck can be close under the top.
    let mut neck = (g.centre(end), across(mesh, g.centre(end))?);
    let deep = dot(sub(feeder, neck.0), pull);
    let under = sub(feeder, scale(pull, deep.max(2.0 * UNDER)));
    if let Some(up) = neck_below(mesh, under, feeder, pull)?
        && up.1 < neck.1 - 1e-6
    {
        neck = up;
    }
    for pair in on_way.windows(2) {
        let (p, q) = (g.centre(pair[0]), g.centre(pair[1]));
        if parted(mesh, p, q) {
            return None;
        }
        let least = narrowest(mesh, p, q)?;
        if least.1 < neck.1 - 1e-6 {
            neck = least;
        }
    }
    let neck = if neck.1 < NARROW * section {
        Some(neck)
    } else if neck.1 >= SAME * section {
        None
    } else {
        return None;
    };
    Some(Way { feeder, neck })
}
