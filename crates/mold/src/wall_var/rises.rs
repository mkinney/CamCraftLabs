//! MOLD-WALL-VAR (CamCraftLabs#1177, #1183, #1194, #1203, #1230, #1284): tells the thick edge behind
//! a taper, whichever way the pull is, from the foot of a low rim that has a thinner tip, and the
//! measures of a low foot ring under a cup from the walls of the part.
//! Provenance: our own geometry; the shares are our own choices.

use super::rim;
use super::skin::{Skins, Width};
use super::solid::{END_SECTION, through};
use super::taper::Pairs;
use super::{ALONG, LIKE_MOST, LIKE_SHARE, PARALLEL, Part, SAME_LENGTH};
use crate::sample::dist;
use crate::topo::middle;
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet};

/// The part past a plate is followed over at most this many steps of LIKE_SHARE of the rim's thickness:
/// twice that thickness, more than END_SECTION times (our own choice).
const PAST_STEPS: usize = 40;

/// One skin of a wall measure: the skin, the point on it and the outward normal there.
type Side = (usize, V, V);

/// True when a taper leads up to the region from a thinner wall, whichever way the pull is: from the
/// two skins of a measure, runs of skins that lean against them (`Skins::leaning_run`) come to the two
/// skins of a wall thinner than `t`, the thinnest measure of the region, by more than LIKE_MOST. The
/// taper may be on one side of the wall, whose other skin then goes on straight, or on both
/// (CamCraftLabs#1183). `taper::led` asks for a taper that leans against the pull, and sees none on a
/// wall that stands along the pull and thickens towards an edge along it (CamCraftLabs#1177).
///
/// A rim whose tip is thinner than its foot has such a taper too, but it leads to no wall: from the
/// foot to the tip the rim is lower than it is thick (`length`), and the ball beside it is in the
/// plate that it stands on (CamCraftLabs#1183). A rim on both faces of a thinner plate is one wall.
pub(super) fn rises_to(p: &Part, region: &[(usize, f64)], t: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    // The measures between each two skins.
    let mut between: BTreeMap<(usize, usize), Vec<(usize, f64)>> = BTreeMap::new();
    for &(i, t_i) in region {
        if let Some(g) = pairs.far[i] {
            let own = pairs.own[i];
            let of_it = between.entry((own.min(g), own.max(g))).or_default();
            of_it.push((i, t_i));
        }
    }
    between.values().any(|of_it| {
        // Asked at the measure nearest to their middle: at a corner of a skin its least chord slants
        // and is not the way across it.
        let points: Vec<V> = of_it.iter().map(|m| f.samples[m.0].p).collect();
        let mid = middle(&points);
        let off = |m: &&(usize, f64)| dist(f.samples[m.0].p, mid);
        let nearest = of_it.iter().min_by(|x, y| off(x).total_cmp(&off(y)));
        let Some((&(i, t_i), g)) = nearest.and_then(|m| Some((m, pairs.far[m.0]?))) else {
            return false;
        };
        let s = &f.samples[i];
        let a = (pairs.own[i], s.p, s.n);
        let b = (g, sub(s.p, scale(s.n, t_i)), f.back[i]);
        let (on_a, on_b) = (
            reached(p, &pairs.skins, a, g),
            reached(p, &pairs.skins, b, a.0),
        );
        thinner(p, pairs, (a, &on_a), (b, &on_b), t)
            .into_iter()
            .any(|thin| length(p, &pairs.skins, (a, b), thin) >= t - SAME_LENGTH)
    })
}

/// The skins that a wall may have on the side of `top`: `top` itself, the taper that leads up to it,
/// and the skins next to that taper, without `across`.
fn reached(p: &Part, skins: &Skins, (top, _, n): Side, across: usize) -> BTreeSet<usize> {
    let run = skins.leaning_run(p.mesh, (top, n), across);
    let beside = run.iter().flat_map(|&at| skins.beside(at));
    let mut all: BTreeSet<usize> = beside.filter(|&h| h != across).collect();
    all.extend(run.iter().copied());
    all.insert(top);
    all
}

/// The walls thinner than `t` by more than LIKE_MOST between a skin of `on_a` and one of `on_b`: for
/// each pair of skins the measure nearest to the one between `a` and `b`, as its two sides. The two
/// ends of a strip are next to the tapers on both of its sides, and its width is no such wall: the
/// skins look the way of `a`.
fn thinner(
    p: &Part,
    pairs: &Pairs,
    (a, on_a): (Side, &BTreeSet<usize>),
    (b, on_b): (Side, &BTreeSet<usize>),
    t: f64,
) -> Vec<(Side, Side)> {
    let f = p.field;
    let mut nearest: BTreeMap<(usize, usize), (f64, (Side, Side))> = BTreeMap::new();
    for j in (0..f.samples.len()).filter(|&j| f.facing[j] <= PARALLEL) {
        let (Some(w), Some(far)) = (f.wall(j), pairs.far[j]) else {
            continue;
        };
        let s = &f.samples[j];
        if w >= (1.0 - LIKE_MOST) * t - SAME_LENGTH || dot(s.n, a.2).abs() <= ALONG {
            continue;
        }
        let near = (pairs.own[j], s.p, s.n);
        let across = (far, sub(s.p, scale(s.n, w)), f.back[j]);
        for (x, y) in [(near, across), (across, near)] {
            let same = (x.0, y.0) == (a.0, b.0);
            if same || !on_a.contains(&x.0) || !on_b.contains(&y.0) {
                continue;
            }
            let d = dist(x.1, a.1);
            let best = nearest.entry((x.0, y.0)).or_insert((d, (x, y)));
            if d < best.0 {
                *best = (d, (x, y));
            }
        }
    }
    nearest.into_values().map(|n| n.1).collect()
}

/// The way across the land `land` of a wall whose other skin is `behind`.
pub(super) fn way_across(p: &Part, skins: &Skins, land: Side, behind: usize) -> Option<V> {
    (skins.way_of_taper(p.mesh, (land.0, land.2), behind))
        .or_else(|| Some(skins.width(p.mesh, land.0, land.1, land.2)?.1))
}

/// How long the wall is from the far end of the region to the far end of the thinner wall `x`, `y`,
/// across the land of the region between `a` and `b`: on each side over the skin of the region and
/// that of the thinner wall, and the shorter of the two. The outer side of a rim goes on down the edge
/// of the plate; its inner side ends at the plate, unless the rim goes on past it (`past_a_plate`).
fn length(p: &Part, skins: &Skins, (a, b): (Side, Side), (x, y): (Side, Side)) -> f64 {
    // The way across the land, on a side where the taper is.
    let (land, behind) = if x.0 == a.0 { (b, a.0) } else { (a, b.0) };
    let Some(d) = way_across(p, skins, land, behind) else {
        return f64::MAX;
    };
    let over = |from: Side, across: Side, to: Side| {
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for (skin, at, _) in [from, to] {
            let from_a = dot(sub(at, a.1), d);
            let (u, v) = skins.chord(p.mesh, skin, at, d).unwrap_or((0.0, 0.0));
            lo = lo.min(from_a + u);
            hi = hi.max(from_a + v);
        }
        // The way from the thinner wall to the region and on.
        let on = if dot(sub(to.1, from.1), d) > 0.0 {
            scale(d, -1.0)
        } else {
            d
        };
        past_a_plate(p, from, across, on).map_or(hi - lo, |whole| whole.max(hi - lo))
    };
    over(a, b, x).min(over(b, a, y))
}

/// The whole height of a rim that stands on both faces of a plate, as that of a wheel on its web:
/// None unless the side `a` ends at a plate on the way `on`, the plate is thinner than the rim
/// between `a` and `b`, and the rim goes on past it (`Past::Rim`, CamCraftLabs#1194): as the same wall,
/// at most LIKE_MOST thinner, or as a short half, at most END_SECTION times as high as it is thick and at
/// least as thick as the plate, which is no wall without the other half. A rim on a plate as thick as
/// it is wide, or thicker, is two low rims, and each is judged by its own height. So is a foot ring
/// under a cup: past the floor comes the wall of the cup, a thinner and taller wall of its own
/// (CamCraftLabs#1203). A fillet between floor and wall is as wide there as the ring, so the part is
/// followed up to its end and measured above the fillet. The wall of a tray that is as low as a
/// short half still counts as one.
pub(super) fn past_a_plate(p: &Part, a: Side, b: Side, on: V) -> Option<f64> {
    match past(p, a, b, on)? {
        Past::Rim => through(p, middle(&[a.1, b.1]), on),
        Past::Wall { .. } => None,
    }
}

/// What stands on the far face of a plate that is thinner than the rim on its near face.
enum Past {
    /// The rim goes on: the same wall, or a short half.
    Rim,
    /// A thinner and taller wall of its own, as that of a cup over its foot ring. `near` is the way from
    /// the measure of the ring to the plate.
    Wall { near: f64 },
}

/// True when the region is the width of a low foot ring under a cup: at every measure of it, past the
/// plate that the ring stands on comes a thinner and taller wall of its own (`Past::Wall`), and the
/// ring is lower than it is thick. The pull does not matter, and the rim of a wheel and the thick end of
/// a plate are no such ring (CamCraftLabs#1230).
pub(super) fn is_foot_ring(p: &Part, region: &[(usize, f64)], pairs: &Pairs) -> bool {
    let f = p.field;
    !region.is_empty()
        && region.iter().all(|&(i, t)| {
            let Some(g) = pairs.far[i] else {
                return false;
            };
            let s = &f.samples[i];
            let a = (pairs.own[i], s.p, s.n);
            let b = (g, sub(s.p, scale(s.n, t)), f.back[i]);
            let low = |a: Side, b: Side, on: V| {
                let Some(Past::Wall { near }) = past(p, a, b, on) else {
                    return false;
                };
                // From the plate down to the tip.
                let down = p.mesh.hit(middle(&[a.1, b.1]), scale(on, -1.0));
                down.is_some_and(|(d, _)| near + d < t - SAME_LENGTH)
            };
            [(a, b), (b, a)].into_iter().any(|(a, b)| {
                way_across(p, &pairs.skins, a, b.0)
                    .is_some_and(|d| low(a, b, d) || low(a, b, scale(d, -1.0)))
            })
        })
}

/// What stands past the plate at which the side `a` of the rim between `a` and `b` ends on the way `on`:
/// None when no plate is there, it is as thick as the rim, or no more than a lip that is low and thinner
/// than the plate stands on its far face.
fn past(p: &Part, a: Side, b: Side, on: V) -> Option<Past> {
    let t = dist(a.1, b.1);
    let leaves = |from: V, way: V| {
        let (d, tri) = p.mesh.hit(from, way)?;
        (dot(p.mesh.tris.get(tri)?.n, way) > 0.0).then_some(d)
    };
    // From beside the rim to the near and the far face of the plate: half the rim's thickness out, or
    // half way to a rib that is nearer than that thickness.
    let off = add(a.1, scale(a.2, SAME_LENGTH));
    let free = p.mesh.hit(off, a.2).map_or(t, |h| h.0.min(t));
    let beside = add(a.1, scale(a.2, free / 2.0));
    let near = p.mesh.hit(beside, on)?.0 + SAME_LENGTH;
    let plate = leaves(add(beside, scale(on, near)), on)? + SAME_LENGTH;
    if plate >= t - SAME_LENGTH {
        return None;
    }
    // Across the rim, a little past the plate.
    let mid = middle(&[a.1, b.1]);
    // Up along the middle of the part past the plate, in steps, to its end: its thickness at each step.
    let step = LIKE_SHARE * t;
    let mut at = add(mid, scale(on, near + plate + step));
    let mut widths = Vec::new();
    while widths.len() < PAST_STEPS {
        let (Some(u), Some(v)) = (leaves(at, a.2), leaves(at, scale(a.2, -1.0))) else {
            break;
        };
        widths.push(u + v);
        // Not into a second plate or a rib that stands on this side.
        if u + v <= (1.0 + LIKE_MOST) * t {
            at = add(at, scale(a.2, (u - v) / 2.0));
        }
        if leaves(at, on).is_none_or(|d| d <= step) {
            break;
        }
        at = add(at, scale(on, step));
    }
    let high = widths.len() as f64 * step + leaves(at, on).unwrap_or(0.0).min(step);
    // Above a fillet at the plate: at most as high up as the rim is thick, and for the short half lower
    // down, below the slope to its tip.
    let width = |up: f64| {
        let k = (up.min(t) / step) as usize;
        widths.get(k.saturating_sub(1)).copied()
    };
    let same = width(high / 2.0)? >= (1.0 - LIKE_MOST) * t - SAME_LENGTH;
    let short = high <= END_SECTION * width(high / 4.0)? + SAME_LENGTH;
    let half = short && width(0.0)? >= plate - SAME_LENGTH;
    if same || half {
        return Some(Past::Rim);
    }
    (!short).then_some(Past::Wall { near })
}

/// True when the wall measure at sample `i` (thickness `t`) is the width of a low foot ring under a
/// cup, at whichever pull the part is read (CamCraftLabs#1284): the ring stands on the plate that is
/// its floor, and past the plate comes a thinner and taller wall of its own, the cup's. Either the
/// measure is across the side of the ring (`ring_side`, what `is_foot_ring` asks of a region at one
/// measure), or it is up through the tip of the ring (`ring_column`), from the tip face or from the
/// floor over the ring down to the tip. The rim of a wheel and the thick end of a plate are no such
/// ring: the rim of a wheel goes on through the plate as the same wall (`Past::Rim`), and past the
/// end of a plate there is no recess and plate for the ray to read.
pub(super) fn is_ring_measure(p: &Part, i: usize, t: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    let Some(g) = pairs.far[i] else {
        return false;
    };
    let s = &f.samples[i];
    let a = (pairs.own[i], s.p, s.n);
    let b = (g, sub(s.p, scale(s.n, t)), f.back[i]);
    let wa = pairs.skins.width(p.mesh, a.0, a.1, a.2);
    let wb = pairs.skins.width(p.mesh, b.0, b.1, b.2);
    ring_side(p, t, &pairs.skins, (a, wa), (b, wb))
        || ring_column(p, a, b, wa)
        || ring_column(p, b, a, wb)
}

/// True when the measure is across the side of a low foot ring: the ring stands on the plate that
/// is its floor, and past the plate comes a thinner and taller wall of its own (`Past::Wall`, as
/// `is_foot_ring` asks of a region), the ring lower than it is thick. The way to the plate is the
/// least chord of the skin the measure stands on, both ways: it is square to the side of the ring
/// and does not turn with the pull (CamCraftLabs#1284).
fn ring_side(
    p: &Part,
    t: f64,
    skins: &Skins,
    a: (Side, Option<Width>),
    b: (Side, Option<Width>),
) -> bool {
    let low = |land: Side, across: Side, on: V| {
        let Some(Past::Wall { near }) = past(p, land, across, on) else {
            return false;
        };
        // From the plate down to the tip.
        let down = p.mesh.hit(middle(&[land.1, across.1]), scale(on, -1.0));
        down.is_some_and(|(d, _)| near + d < t - SAME_LENGTH)
    };
    // The way from the side of the ring to the skins beside it: the floor above and the tip below
    // are flat skins square to the side, so the way to them is their normal. The least chord of a
    // round side can slant off that way near an edge of the side, where it leaves the flat strip
    // of the mesh it stands on (CamCraftLabs#1284). The land must be lower than the measure is
    // thick -- the ring is lower than it is wide -- and the way must end within the measure: a
    // wall that stands tall is no ring's side.
    let beside_ways = |land: Side, across: Side| {
        skins.beside(land.0).any(|h| {
            let sum = skins
                .tris(p.mesh, h)
                .fold([0.0; 3], |acc, tri| add(acc, tri.n));
            len(sum) >= SAME_LENGTH && {
                let n = unit(sum);
                [n, scale(n, -1.0)].into_iter().any(|on| {
                    dot(on, land.2).abs() <= 0.5
                        && skins
                            .chord(p.mesh, land.0, land.1, on)
                            .is_some_and(|(lo, hi)| hi - lo < t - SAME_LENGTH)
                        && low(land, across, on)
                })
            }
        })
    };
    let asked = |(land, across): (&Side, &Side), w: &Option<Width>| {
        let Some((wide, d, _)) = w else {
            return false;
        };
        low(*land, *across, *d)
            || low(*land, *across, scale(*d, -1.0))
            || (*wide < t - SAME_LENGTH && beside_ways(*land, *across))
    };
    asked((&a.0, &b.0), &a.1) || asked((&b.0, &a.0), &b.1)
}

/// True when the measure is up through the tip of the ring: the ray goes through the ring and the
/// plate that it stands on, from the tip face (`a` is the ring's tip) or from the floor over the
/// ring down to the tip (`b` is), to the wall of the cup above. At each end of the least chord of
/// the tip face the part ends into the recess air beside the ring; up from the recess the ray meets
/// the plate, the ring is lower than it is wide, and beyond the plate -- read above any fillet at
/// the floor -- stands a wall at most as wide as the ring and at least END_SECTION times as high as
/// it is thick (CamCraftLabs#1284). The wheel's rim is no such column: above its tip face there is
/// nothing for the way to meet. Nor is the thick end of a plate: past its end the part does not end
/// into a recess with a plate beyond it. Nor is a pad under the floor, or the floor beside a groove:
/// the wall does not begin over it.
fn ring_column(p: &Part, a: Side, b: Side, wa: Option<Width>) -> bool {
    let Some((w, d, (lo, hi))) = wa else {
        return false;
    };
    // Up from the tip face into the part, as the ray goes.
    let up = scale(a.2, -1.0);
    let past_end = 0.05 * w + SAME_LENGTH;
    let end = |x: f64| {
        // Out of the ring past the end of the chord, the way back across it, and how far it goes there.
        let (off, way, over) = if x <= 0.0 {
            (-1.0, d, hi)
        } else {
            (1.0, scale(d, -1.0), -lo)
        };
        // The point just past the end of the tip face, in its plane: the recess air beside the ring.
        let q = add(a.1, scale(d, x + off * past_end));
        if rim::inside(p.mesh, q, way) {
            return false;
        }
        // Up from the recess the ray meets the plate the ring stands on, and the ring is low.
        let Some((h, _)) = p.mesh.hit(q, up) else {
            return false;
        };
        if h < SAME_LENGTH || h >= w - SAME_LENGTH {
            return false;
        }
        // The wall beyond the plate, read above any fillet at the floor: its inner face is met
        // across the way, over the ring and not past it, and it is at most as wide as the ring.
        let c = add(b.1, scale(up, w + SAME_LENGTH));
        let Some((u, k)) = p.mesh.hit(c, way) else {
            return false;
        };
        if u >= over || (p.mesh.tris.get(k)).is_none_or(|tri| dot(tri.n, way) >= 0.0) {
            return false;
        }
        let Some((wall_t, m)) = p.mesh.hit(add(c, scale(way, u + SAME_LENGTH)), way) else {
            return false;
        };
        if p.mesh.tris.get(m).is_none_or(|tri| dot(tri.n, way) <= 0.0) {
            return false;
        }
        if wall_t >= w + SAME_LENGTH {
            return false;
        }
        // The wall stands above the plate at least END_SECTION times as high as it is thick.
        let mid = add(b.1, scale(way, u + wall_t / 2.0));
        let height = p.mesh.hit(mid, up).map_or(0.0, |(dd, _)| dd);
        height >= END_SECTION * wall_t - SAME_LENGTH
    };
    end(lo) || end(hi)
}
