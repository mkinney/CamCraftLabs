//! MOLD-WALL-VAR (CamCraftLabs#1034): tells a main wall from a length through a solid part, by the
//! ball inside the part that touches both skins.
//! Provenance: our own geometry; the shares are our own choices.

use super::near::Round;
use super::{LIKE_MOST, LIKE_SHARE, PARALLEL, Part, plate_rim, rises, taper};
use crate::sample::{Field, ball_fits, ball_fits_slid, dist};
use machinability::geom::{V, add, cross, dot, len, scale, sub};
use std::cell::OnceCell;

/// True when sample `j` is on a wall of its own whose two skins are parallel and that is thinner
/// than `t` by more than LIKE_SHARE: a ball there that fills `t` within FILLS fills that thinner
/// wall, and says nothing about the thicker region beside it, as on a 2.5 mm plate beside an end
/// 2.75 mm thick (review of CamCraftLabs#1063 at 92c41fc1). The step between such walls is the
/// earlier rule's to judge. Under a taper the skins are not parallel, and the ball there may
/// certify the edge behind it (CamCraftLabs#1053).
fn in_thinner_wall(f: &Field, j: usize, t: f64) -> bool {
    f.facing[j] <= PARALLEL && f.ray[j].is_some_and(|(w, _)| w < (1.0 - LIKE_SHARE) * t)
}

/// In a main wall the inside ball reaches at least this share of the ray: it touches both skins.
/// Where it nowhere does, the ray is a length through a solid part (our own choice).
const FILLS: f64 = 0.9;

/// The part through the centre of the ball beside a region of the earlier rule, at its thinnest
/// across the normal of the ball's skin, is at most this many times the region's thickness (our
/// own choice, review of CamCraftLabs#1063): a short thick end of a plate is 1.05 to 1.11 times as tall as it is
/// wide, the plate under a low rim twice as tall as the rim is wide.
pub(super) const END_SECTION: f64 = 1.5;

/// True when the region of (sample, thickness) is a wall: the inside ball fills it at one
/// sample or more, or fills the part right beside it. One is enough: in a part about as wide as
/// it is thick the ball fits only under the middle, where few samples are. The mesh decides, so
/// a stray sample does not pass: the ball of the field is too large on wide samples.
pub(super) fn is_wall(p: &Part, region: &[(usize, f64)]) -> bool {
    region.iter().any(|&(i, t)| fills(p, i, t)) || filled_beside(p, region)
}

/// The test of a wall of the earlier rule (CamCraftLabs#1034, #1035), where it is right: the ball
/// fills the region at one sample or more, or a ball that fills the region's thickness touches the
/// region's own skin right beside it, not farther than its own radius, and the part through the
/// centre of that ball, at its thinnest across the normal of its skin, is from LIKE_SHARE less
/// than the region's thickness to END_SECTION times it. A thin wall beside a solid length does not
/// make the length a wall: the ball must fill the region's thickness. A short thick end of a plate is such a wall: it is about
/// as tall as it is wide. The width of a low rim is not: the plate goes on under the rim, and the
/// part there is twice as tall as the rim is wide. Nor is the width of an end that is wider than
/// it is tall: the end is as thick as it is tall (review of CamCraftLabs#1063).
/// Behind a taper the part may be thicker across than END_SECTION: the plate runs on that way under
/// the taper, and the taper tells that the region is the end of that plate (CamCraftLabs#1177), but
/// not when it only leads to the thinner tip of a low rim (`rises`, CamCraftLabs#1183).
/// Nor does the section make the width of a low foot ring under a cup a wall: from the inner side of the
/// ring the ball lies under the floor, short of the wall of the cup, and the section there is the
/// height of the ring and the floor (`rises::is_foot_ring`, CamCraftLabs#1230).
/// Nor does the ball that fills it, nor does the section, make the height of a low rim with the
/// plate a wall: the rim is a lip on the plate, the ball fills the rim and the plate together, and
/// the part has a rim of that width left out as a lip on the plate
/// (`plate_rim::is_rim_height`, CamCraftLabs#1322).
pub(super) fn is_wall_earlier(p: &Part, region: &[(usize, f64)], pairs: &taper::Pairs) -> bool {
    let f = p.field;
    let least = region.iter().map(|r| r.1).fold(f64::MAX, f64::min);
    // Each asked only where the gates need it, and once.
    let lip = OnceCell::new();
    let is_lip = || *lip.get_or_init(|| plate_rim::is_rim_height(p, region, pairs));
    // The ball that fills the region is a wall of the part, unless the region is the height of a
    // low rim with the plate: there the ball fills the rim and the plate together, and the plate
    // under the rim is the wall (CamCraftLabs#1322).
    if region.iter().any(|&(i, t)| fills(p, i, t)) && !is_lip() {
        return true;
    }
    // A measure is beside a sample only within half its thickness: samples outside the box of
    // the region grown by that are not looked at (CamCraftLabs#1063, for speed).
    let most = region.iter().map(|r| r.1).fold(0.0, f64::max);
    let round = Round::new(region.iter().map(|r| f.samples[r.0].p), most / 2.0);
    let in_region = member(f.samples.len(), region);
    let tapered = OnceCell::new();
    let ring = OnceCell::new();
    (0..f.samples.len())
        .filter(|&j| f.ball[j] >= FILLS * least && !in_region[j] && round.holds(f.samples[j].p))
        .any(|j| {
            let s = &f.samples[j];
            // The thinnest measure of the region that the ball at `j` is beside.
            let t = region
                .iter()
                .filter(|&&(i, t)| {
                    let o = &f.samples[i];
                    dot(o.n, s.n) >= -PARALLEL && dist(o.p, s.p) <= t / 2.0
                })
                .map(|r| r.1)
                .fold(f64::MAX, f64::min);
            t < f64::MAX && fills(p, j, t) && {
                let c = sub(s.p, scale(s.n, FILLS * t / 2.0));
                // The thinnest section across: not thinner than the region, whose width is
                // then the long side of a block, and not much thicker, as under a low rim.
                let section = least_across(p, c, s.n);
                section >= (1.0 - LIKE_SHARE) * t
                    && ((section <= END_SECTION * t
                        && !*ring.get_or_init(|| rises::is_foot_ring(p, region, pairs))
                        && !is_lip())
                        || *tapered.get_or_init(|| rises::rises_to(p, region, least, pairs)))
            }
        })
}

/// The length of the part through `c` along `n`, from skin to skin.
pub(super) fn through(p: &Part, c: V, n: V) -> Option<f64> {
    let to = |way: V| p.mesh.hit(c, way).map(|(d, _)| d);
    to(n).zip(to(scale(n, -1.0))).map(|(a, b)| a + b)
}

/// The thinnest section of the part through `c` across the normal `n` (f64::MAX if none).
fn least_across(p: &Part, c: V, n: V) -> f64 {
    across(n)
        .filter_map(|w| through(p, c, w))
        .fold(f64::MAX, f64::min)
}

/// Ways across the normal `n`, every 22.5 degrees of a half turn.
fn across(n: V) -> impl Iterator<Item = V> {
    let a = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = cross(n, a);
    let u = scale(u, 1.0 / len(u));
    let v = cross(n, u);
    (0..8).map(move |k| {
        let w = f64::from(k) * std::f64::consts::PI / 8.0;
        add(scale(u, w.cos()), scale(v, w.sin()))
    })
}

/// Which of `count` samples are in the region.
fn member(count: usize, region: &[(usize, f64)]) -> Vec<bool> {
    let mut out = vec![false; count];
    for r in region {
        if let Some(x) = out.get_mut(r.0) {
            *x = true;
        }
    }
    out
}

/// True when the ball at sample `i` reaches the share FILLS of the thickness `t`.
fn fills(p: &Part, i: usize, t: f64) -> bool {
    let s = &p.field.samples[i];
    p.field.ball[i] >= FILLS * t && ball_fits(p.mesh, s.p, s.n, FILLS * t)
}

/// True when a ball that fills the thickness of the region touches a skin parallel or opposite
/// to the region's own skin right beside it, at any sample spacing. A thick edge behind a taper
/// is such a wall: its end face keeps the ball out of the narrow edge, and the ball sits on the
/// skin opposite the edge, under the taper, slid within the region's own radius. The ball must
/// fill the region's thickness and not only the wall where it is: a thin wall beside a solid
/// length does not make the length a wall. The part must also be about that thick where the ball
/// comes to rest, measured through its centre: a plate holds a ball as wide as a low rim on it, but
/// the part goes on behind the ball, so it touches no second skin and says nothing about the rim.
/// The thickness at the host does not tell: from a step on the rim the ball slides down into the
/// plate (reviews of CamCraftLabs#1063).
fn filled_beside(p: &Part, region: &[(usize, f64)]) -> bool {
    let f = p.field;
    // A measure is beside a sample only within its own thickness of its sample or of the point
    // across: samples outside the box of those points grown by the largest thickness are not
    // looked at (CamCraftLabs#1063, for speed).
    let most = region.iter().map(|r| r.1).fold(0.0, f64::max);
    // (sample point, point across, normal, thickness) of each measure of the region.
    let marks: Vec<(V, V, V, f64)> = region
        .iter()
        .map(|&(i, t)| {
            let o = &f.samples[i];
            (o.p, sub(o.p, scale(o.n, t)), o.n, t)
        })
        .collect();
    let round = Round::new(marks.iter().flat_map(|m| [m.0, m.1]), most);
    let in_region = member(f.samples.len(), region);
    (0..f.samples.len())
        .filter(|&j| !in_region[j] && round.holds(f.samples[j].p))
        .any(|j| {
            let s = &f.samples[j];
            // A region sample whose skin the ball at `j` may touch: parallel or opposite to the
            // skin of `j`, within the region's own diameter of the sample or of the point across
            // the wall from it.
            let beside = |&(at, across, n, t): &(V, V, V, f64)| {
                dot(n, s.n).abs() >= -PARALLEL && dist(s.p, at).min(dist(s.p, across)) <= t
            };
            // The thinnest measure of the region that the ball at `j` is beside.
            let t = marks
                .iter()
                .filter(|m| beside(m))
                .map(|m| m.3)
                .fold(f64::MAX, f64::min);
            // The ball of the region's thickness fits at `j`, slid along its own skin by at
            // most the region's radius; its centre stays within that radius of the region, or of
            // the point across the wall from it, measured along the skin: the depth of the
            // centre below the skin of `j` is the ball's own radius, not reach
            // (CamCraftLabs#1053).
            t < f64::MAX
                && !in_thinner_wall(f, j, t)
                && ball_fits_slid(p.mesh, s.p, s.n, FILLS * t, t / 2.0).is_some_and(|c| {
                    let along = |q: V| {
                        let v = sub(c, q);
                        len(sub(v, scale(s.n, dot(v, s.n))))
                    };
                    // The part through the centre is about the region's thickness along the
                    // host's normal, and thinnest that way, within LIKE_SHARE: across an end
                    // that is wider than it is tall the ray measures the width, and a ball that
                    // fills that width within FILLS still fits in the end, held by its top and
                    // bottom (review of CamCraftLabs#1063 at 14bcca42).
                    through(p, c, s.n).is_some_and(|w| {
                        w <= (1.0 + LIKE_MOST) * t
                            && least_across(p, c, s.n) >= (1.0 - LIKE_SHARE) * w
                    }) && region.iter().any(|&(i, t_o)| {
                        let o = &f.samples[i];
                        dot(o.n, s.n).abs() >= -PARALLEL
                            && along(o.p).min(along(sub(o.p, scale(o.n, t_o)))) <= t / 2.0
                    })
                })
        })
}
