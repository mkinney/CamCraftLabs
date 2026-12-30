//! MOLD-WALL-VAR (CamCraftLabs#1589): tells a short raised section in the middle of a bar, a pad on it,
//! from a wall of its own, where the bar's width is all that measures the section.
//! Provenance: our own geometry; the share is the one of every main wall (`pad_area_share`).

use super::bar::Across;
use super::{LIKE_MOST, Part, SAME_LENGTH, Wall};
use crate::sample::dist;
use crate::topo::middle;
use machinability::geom::{V, cross, dot, len, scale, sub, unit};

/// A measure of a bar's width, or of a section of it that is higher than the bar is wide.
pub(super) struct Measure {
    /// What it counts with for a wall; None when it is a width that does not count.
    pub(super) wall: Option<Wall>,
    /// The thinner wall of the bar there, where the measure is a width of it.
    pub(super) bar: Option<Across>,
}

/// The walls of the region `all` without the pads on its bar. The width of a bar is one region all along
/// it, and has its share of the wall measures by the parts of the bar that are thinner the other way.
/// Those measures go, or count with the thickness of the bar; the ones over a raised section higher than
/// the bar is wide stay. They are a wall only when they are at least `least`, the share of every main
/// wall, by themselves, or at an end of the bar: a thick end is a wall at any share (CamCraftLabs#1068,
/// #1099). Fewer, with the thinner bar going on past both sides of them (`goes_on_both_ways`), are a
/// pad.
pub(super) fn without_pads(p: &Part, all: &[Measure], least: f64) -> Vec<Wall> {
    let mut walls: Vec<Wall> = all.iter().filter_map(|m| m.wall).collect();
    if !all.iter().any(|m| m.bar.is_some()) {
        return walls;
    }
    walls.sort_by(|a, b| a.t.total_cmp(&b.t));
    let like = walls.chunk_by(|a, b| b.t <= a.t * (1.0 + LIKE_MOST));
    like.filter(|like| like.len() as f64 >= least || !goes_on_both_ways(p, all, like))
        .flatten()
        .copied()
        .collect()
}

/// True when the bar goes on past both sides of the measures `like`, thinner than they are: on each side
/// the nearest measure of the bar's width there is in sight of one of them, from the middle of the one to
/// the middle of the other through the part. Another arm of a bent bar is not in sight.
fn goes_on_both_ways(p: &Part, all: &[Measure], like: &[Wall]) -> bool {
    let samples = &p.field.samples;
    let points: Vec<V> = like.iter().map(|w| samples[w.sample].p).collect();
    let mid = middle(&points);
    let thin = like.iter().map(|w| w.t).fold(f64::MAX, f64::min);
    // The measures of the width where the bar is thinner: the point, the normal of its skin and of the
    // bar's, the middle.
    let bar: Vec<(V, V, V, V)> = (all.iter())
        .filter_map(|m| {
            let b = (m.bar.as_ref()).filter(|b| b.parallel && b.t < thin - SAME_LENGTH)?;
            let s = &samples[b.sample];
            Some((s.p, s.n, b.n, sub(s.p, scale(s.n, b.wide / 2.0))))
        })
        .collect();
    let nearest = |of: &dyn Fn(V) -> bool| {
        (bar.iter().filter(|b| of(b.0)))
            .min_by(|a, b| dist(a.0, mid).total_cmp(&dist(b.0, mid)))
            .copied()
    };
    let Some((_, n, across, _)) = nearest(&|_| true) else {
        return false;
    };
    let along = unit(cross(n, across));
    let ends = |way: V| points.iter().map(|&q| dot(q, way)).fold(f64::MIN, f64::max);
    [along, scale(along, -1.0)].into_iter().all(|way| {
        let end = ends(way);
        nearest(&|q| dot(q, way) > end).is_some_and(|(_, _, _, to)| {
            like.iter().any(|w| {
                let s = &samples[w.sample];
                let from = sub(
                    s.p,
                    scale(s.n, p.field.ray[w.sample].map_or(w.t, |r| r.0) / 2.0),
                );
                let line = sub(to, from);
                (p.mesh.hit(from, unit(line))).is_none_or(|(far, _)| far > len(line))
            })
        })
    })
}
