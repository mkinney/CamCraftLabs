//! MOLD-WALL-VAR (CamCraftLabs#1213): the rim of a wheel on a fine mesh, where the ball of the field
//! accepts too few of its measures for one main wall.
//! Provenance: our own geometry.

use super::regions::Walls;
use super::rises::{past_a_plate, way_across};
use super::{Common, LIKE_MOST, PARALLEL, Part, Region, SAME_LENGTH, drafted, on};
use machinability::geom::{scale, sub};

/// The regions of the rims of wheels that the earlier rule left out: none of its regions `found` is about
/// as thick.
///
/// On a fine mesh the samples of a rim near the edge of their skin lose their ball to the taper of the
/// tip, and `Field::wall` lets them go: what is left of the rim parts into arcs, each too small for a
/// main wall. Here the ray alone measures the rim, and what stands on the web is the evidence instead of
/// the ball: every measure, with or without its ball, is of a rim that goes on through a thinner plate
/// (`on_a_rim`). A low rim on one face and the foot ring of a cup have no such measure, however their
/// measures part. The share of a main wall is asked of all these measures, and the range is that of
/// the measures the ball accepts.
pub(super) fn rims(p: &Part, common: &Common, found: &[Region]) -> Vec<Region> {
    let field = p.field;
    let ball = |m: &(usize, f64)| field.wall(m.0).is_some();
    let mut all: Vec<(usize, f64)> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, &common.out_of_it))
        .filter_map(|i| Some((i, field.ray[i]?.0)))
        .filter(|m| m.1 <= common.top)
        .collect();
    // The heights of rims and ledges are in no region, but in the whole that the share is of, as in the
    // earlier rule (the ruling on CamCraftLabs#1080).
    let mut whole = all.iter().filter(|m| ball(m)).count();
    all.retain(|m| !common.pairs.ledge[m.0]);
    // A wall about as thick is found: one more arc of it would only add the slant of its mesh.
    let known = |t: f64| {
        let like = |r: &Region| t >= (1.0 - LIKE_MOST) * r.lo && t <= (1.0 + LIKE_MOST) * r.hi;
        found.iter().any(like)
    };
    let share = |g: &Vec<(usize, f64)>, whole: usize| g.len() as f64 >= common.pad * whole as f64;
    // What stands on the web is asked last, for speed: a group that is too small, or whose every
    // thickness is known, has no smaller group in it that is a new wall.
    let mut rims: Vec<(usize, f64)> = (groups(p, &all).into_iter())
        .filter(|g| share(g, whole) && g.iter().any(|m| ball(m) && !known(m.1)))
        .flatten()
        .filter(|m| on_a_rim(p, common, m.0, m.1))
        .collect();
    rims.sort_by_key(|m| m.0);
    let lost = rims.iter().filter(|m| !ball(m)).count();
    // No measure without its ball: the earlier rule has seen all there is.
    if lost == 0 {
        return Vec::new();
    }
    whole += lost;
    (groups(p, &rims).into_iter())
        .filter(|g| share(g, whole))
        .filter_map(|g| {
            let of_the_ball: Vec<_> = g.into_iter().filter(ball).collect();
            let mut t: Vec<f64> = of_the_ball.iter().map(|m| m.1).collect();
            t.sort_by(f64::total_cmp);
            if known(*t.get(t.len() / 2)?) {
                return None;
            }
            let walls = Walls::new(p, &of_the_ball);
            Region::of(drafted(p, &walls.at))
        })
        .collect()
}

/// The groups of like thickness among the measures `all`.
fn groups(p: &Part, all: &[(usize, f64)]) -> Vec<Vec<(usize, f64)>> {
    let every: Vec<usize> = (0..all.len()).collect();
    (Walls::new(p, all).groups(&every).into_iter())
        .map(|g| g.into_iter().filter_map(|k| all.get(k).copied()).collect())
        .collect()
}

/// True when the measure at sample `i` (thickness `t`) is across a rim that stands on both faces of a
/// thinner plate and is at least as high in all as it is thick (`past_a_plate`, CamCraftLabs#1194,
/// #1203), seen from either of its two skins.
fn on_a_rim(p: &Part, common: &Common, i: usize, t: f64) -> bool {
    let (f, pairs) = (p.field, &common.pairs);
    let Some(g) = pairs.far[i] else {
        return false;
    };
    let s = &f.samples[i];
    let a = (pairs.own[i], s.p, s.n);
    let b = (g, sub(s.p, scale(s.n, t)), f.back[i]);
    [(a, b), (b, a)].into_iter().any(|(a, b)| {
        way_across(p, &pairs.skins, a, b.0).is_some_and(|d| {
            [d, scale(d, -1.0)]
                .into_iter()
                .any(|on| past_a_plate(p, a, b, on).is_some_and(|whole| whole >= t - SAME_LENGTH))
        })
    })
}
