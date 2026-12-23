//! MOLD-WALL-VAR (CamCraftLabs#1034): tells a main wall from a length through a solid part, by the
//! ball inside the part that touches both skins; and (CamCraftLabs#1068) tells the thick end of a
//! wall that rises behind a taper from the same length, by the pair of skins and the taper next
//! to it.
//! Provenance: our own geometry; the shares are our own choices.

use super::rim::ACROSS;
use super::skin::Skins;
use super::{ALONG, LIKE_MOST, PARALLEL, Part, SAME_LENGTH};
use crate::sample::{WALL_OPPOSITE, ball_fits, dist};
use machinability::geom::{V, dot, scale, sub};
use std::collections::{BTreeMap, BTreeSet};

/// The skins of the part (`super::skin`) and what the field's rays say of them.
pub(super) struct Pairs {
    skins: Skins,
    /// The skin of each sample.
    own: Vec<usize>,
    /// The skin that each sample's ray meets.
    far: Vec<Option<usize>>,
    /// The thicknesses each skin carries back to the skin its rays meet, sorted: the two skins of a
    /// wall face each other across it (CamCraftLabs#1053).
    rays: BTreeMap<(usize, usize), Vec<f64>>,
    /// The thinnest wall each skin carries to the skin across: a wall measure whose two skins face
    /// each other nearly parallel, and not the height of a narrow end of the part (`narrow`).
    thinnest: BTreeMap<(usize, usize), f64>,
    /// The skins with a ray that meets the skin across at an angle: a taper, or a part of one.
    leaning: BTreeSet<(usize, usize)>,
    /// For each sample with a wall measure between nearly parallel skins, across the pull or beside
    /// a taper: one of the two is narrower than the nominal wall and stands out of the part
    /// (`super::rim::is_narrow`). False for the others: nothing asks for them.
    pub(super) narrow: Vec<bool>,
}

/// The pairs of the field's rays, by the skin they come from and the skin they meet.
pub(super) fn pairs(p: &Part, nominal: f64) -> Pairs {
    let field = p.field;
    let skins = Skins::new(p.brep, p.mesh);
    let mut all = Pairs {
        own: field.samples.iter().map(|s| skins.of(s.face)).collect(),
        far: field.ray.iter().map(|r| r.map(|r| skins.of(r.1))).collect(),
        rays: BTreeMap::new(),
        thinnest: BTreeMap::new(),
        leaning: BTreeSet::new(),
        narrow: vec![false; field.samples.len()],
        skins,
    };
    for i in 0..field.samples.len() {
        if let (Some((t, _)), Some(g)) = (field.ray[i], all.far[i]) {
            all.rays.entry((all.own[i], g)).or_default().push(t);
            if field.facing[i] > PARALLEL && field.facing[i] < -ALONG {
                all.leaning.insert((all.own[i], g));
            }
        }
    }
    // The skins that a taper to the same skin across may join: only these need their width, and
    // the skins across the pull, for the ledges.
    let joined: BTreeSet<(usize, usize)> = all
        .leaning
        .iter()
        .flat_map(|&(x, g)| all.skins.beside(x).map(move |h| (h, g)))
        .collect();
    for i in 0..field.samples.len() {
        let (Some(t), Some(g)) = (field.wall(i), all.far[i]) else {
            continue;
        };
        let pair = (all.own[i], g);
        let across = dot(field.samples[i].n, p.settings.pull).abs() >= ACROSS;
        if field.facing[i] > PARALLEL || !(across || joined.contains(&pair)) {
            continue;
        }
        all.narrow[i] = super::rim::is_narrow(p, i, nominal, &all.skins);
        if !all.narrow[i] {
            let least = all.thinnest.entry(pair).or_insert(t);
            *least = least.min(t);
        }
    }
    for list in all.rays.values_mut() {
        list.sort_by(f64::total_cmp);
    }
    all
}

impl Pairs {
    /// True when the taper `taper` joins the skin `top` of a wall `t` thick to the wall it rises
    /// from: past the taper, or past more leaning skins that carry it on (a taper of two slopes, a
    /// rounding at its foot), a skin carries a wall to the same skin `g` across, thinner than `t`.
    /// A bevel that slopes away from `top` to the end of the part joins it to no thinner wall and
    /// does not count (review of CamCraftLabs#1080 at fd60e8eb), also with a short flat after it:
    /// that flat is a narrow end of the part, not a wall (the same review at 1c085261).
    fn joins(&self, taper: usize, top: usize, g: usize, t: f64) -> bool {
        let mut seen = BTreeSet::from([taper, top, g]);
        let mut todo = vec![taper];
        while let Some(at) = todo.pop() {
            for h in self.skins.beside(at) {
                if !seen.insert(h) {
                    continue;
                }
                let least = self.thinnest.get(&(h, g));
                if least.is_some_and(|&least| least < t - SAME_LENGTH) {
                    return true;
                }
                if self.leaning.contains(&(h, g)) {
                    todo.push(h);
                }
            }
        }
        false
    }
}

/// True when the measure at sample `i` (thickness `t`) is the thick end of a wall that rises
/// behind a taper (CamCraftLabs#1068), seen from either of its two skins (`led`): the sample's
/// skin may be the land of the edge, or the skin across from it, whose far skin is the land (the
/// bottom under a tapered edge; review of CamCraftLabs#1080). `steep` lets a taper too steep for a
/// wall measure count by its lean alone (`rim::is_ledge`).
pub(super) fn behind_a_taper(p: &Part, i: usize, t: f64, pairs: &Pairs, steep: bool) -> bool {
    let Some(g) = pairs.far[i] else {
        return false;
    };
    let own = pairs.own[i];
    led(p, (own, g), t, pairs, steep) || led(p, (g, own), t, pairs, steep)
}

/// True when the skin `top` is the land of a wall `t` thick to the skin `across` that rises behind
/// a taper: every ray of `top` meets `across` at this one thickness, within LIKE_MOST, so the two
/// skins face each other across a wall of it; and a leaning skin next to `top` -- a taper, whose
/// own rays are too angled for the wall list, sharing an edge with it -- carries a ray of about the
/// same thickness back to `across`, and on its other side joins a thinner wall to it
/// (`Pairs::joins`). The pair is the wall; the taper says the region is the end of the wall it
/// rises from, not a length through a solid part. A taper elsewhere on the part leads no wall up
/// to this skin and certifies nothing (review of CamCraftLabs#1080), and neither does a bevel that
/// slopes away from it to the end of the part (the same review at fd60e8eb).
pub(super) fn led(
    p: &Part,
    (top, across): (usize, usize),
    t: f64,
    pairs: &Pairs,
    steep: bool,
) -> bool {
    let f = p.field;
    let near = |t_o: f64| (t_o - t).abs() <= LIKE_MOST * t + SAME_LENGTH;
    let one = pairs.rays.get(&(top, across)).is_some_and(|list| {
        list.first().is_some_and(|&t_o| near(t_o)) && list.last().is_some_and(|&t_o| near(t_o))
    });
    if !one {
        return false;
    }
    // A steep taper's rays meet the skin across too far off opposite for the window below; its
    // lean -- neither along the pull nor across it -- and the thinner wall it joins are the
    // evidence then (a 45 degree taper from 5 to 6 mm lost main's finding, review of
    // CamCraftLabs#1080).
    let leans = |n: V| {
        let a = dot(n, p.settings.pull).abs();
        a > ALONG && a < ACROSS
    };
    let beside: BTreeSet<usize> = pairs.skins.beside(top).filter(|&h| h != across).collect();
    // A taper too gentle to lean is in the wall list itself: its own measures rise to `t` (an 11
    // degree taper from 2 to 2.4 mm lost main's finding).
    let rises = |h: usize| {
        pairs.rays.get(&(h, across)).is_some_and(|list| {
            list.first().is_some_and(|&a| a < t - SAME_LENGTH)
                && list.last().is_some_and(|&b| near(b))
        })
    };
    if steep
        && beside
            .iter()
            .any(|&h| rises(h) && pairs.joins(h, top, across, t))
    {
        return true;
    }
    let tapers: BTreeSet<usize> = (0..f.samples.len())
        .filter(|&j| {
            let measures_t = f.facing[j] > PARALLEL
                && f.facing[j] <= WALL_OPPOSITE
                && pairs.far[j] == Some(across)
                && f.ray[j].is_some_and(|(tj, _)| near(tj));
            (measures_t || (steep && leans(f.samples[j].n))) && beside.contains(&pairs.own[j])
        })
        .map(|j| pairs.own[j])
        .collect();
    tapers.into_iter().any(|h| pairs.joins(h, top, across, t))
}

/// True when a taper leads the region up from a thinner wall at an end of the part: most of the
/// region's samples behind a taper (`led`, from either skin) have the land of the edge at
/// the end (`super::rim::at_the_end`), the land being the skin that the taper leads up to. A ridge with
/// sloped sides has a few such samples, where a corner of its top gives a short chord to its own
/// end; the land of a tapered edge has them all (review of CamCraftLabs#1080). The taper test is
/// the same for every sample of one skin, one skin across and one thickness.
pub(super) fn led_to_the_end(p: &Part, region: &[(usize, f64)], pairs: &Pairs) -> bool {
    let f = p.field;
    let mut behind: BTreeMap<(usize, usize, u64), bool> = BTreeMap::new();
    let mut led = |top: usize, across: usize, t: f64| {
        *behind
            .entry((top, across, t.to_bits()))
            .or_insert_with(|| led(p, (top, across), t, pairs, false))
    };
    let (mut count, mut ends) = (0usize, 0usize);
    for &(i, t) in region {
        let Some(g) = pairs.far[i] else {
            continue;
        };
        let (own, s) = (pairs.own[i], &f.samples[i]);
        let (land, at) = if led(own, g, t) {
            (own, (s.p, s.n))
        } else if led(g, own, t) {
            (g, (sub(s.p, scale(s.n, t)), f.back[i]))
        } else {
            continue;
        };
        count += 1;
        ends += usize::from(super::rim::at_the_end(p, &pairs.skins, land, at, t));
    }
    count > 0 && 2 * ends >= count
}

/// In a main wall the inside ball reaches at least this share of the ray: it touches both skins.
/// Where it nowhere does, the ray is a length through a solid part (our own choice).
const FILLS: f64 = 0.9;

/// True when the region of (sample, thickness) is a wall: the inside ball fills it at one
/// sample or more, or fills the part right beside it. One is enough: in a part about as wide as
/// it is thick the ball fits only under the middle, where few samples are. The mesh decides, so
/// a stray sample does not pass: the ball of the field is too large on wide samples.
pub(super) fn is_wall(p: &Part, region: &[(usize, f64)]) -> bool {
    region.iter().any(|&(i, t)| fills(p, i, t)) || filled_beside(p, region)
}

/// True when the ball at sample `i` reaches the share FILLS of the thickness `t`.
fn fills(p: &Part, i: usize, t: f64) -> bool {
    let s = &p.field.samples[i];
    p.field.ball[i] >= FILLS * t && ball_fits(p.mesh, s.p, s.n, FILLS * t)
}

/// True when a ball that fills the thickness of the region touches the same skin beside it, not
/// farther than its own radius, at any sample spacing. A thick edge behind a taper is such a wall:
/// its end face keeps the ball out of the narrow edge, and the ball sits under the taper. The ball
/// must fill the region's thickness and not only the wall where it is: a thin wall beside a solid
/// length does not make the length a wall.
fn filled_beside(p: &Part, region: &[(usize, f64)]) -> bool {
    let f = p.field;
    let least = region.iter().map(|r| r.1).fold(f64::MAX, f64::min);
    (0..f.samples.len())
        .filter(|&j| f.ball[j] >= FILLS * least && region.iter().all(|r| r.0 != j))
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
            t < f64::MAX && fills(p, j, t)
        })
}
