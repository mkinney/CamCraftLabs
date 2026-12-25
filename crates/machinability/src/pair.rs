//! The two faces that the jaws of a vise close on (CamCraftLabs#1084): of all the pairs that fit, the
//! smallest opening, but not the top of a small boss when the sides of the part have more contact, nor
//! two thin walls with air between them when another pair has material from jaw to jaw, and no pair
//! of two faces that share no area (CamCraftLabs#1201).
//! Provenance: our own geometry (docs/decisions/1084-hold-ways.md).

use crate::brep::{Brep, Face};
use crate::geom::{V, cross, dot, unit};
use crate::overlap::{Between, Overlap, overlap};
use crate::plan::{all_vertices, planes, range, seat};
use crate::reach::{merged, reach};
use crate::sizes::extent;

/// Normals within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;
/// Positions within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// Jaws that touch this much of the part along their length, low on it, hold all of it: not a boss on
/// it, nor a rib across it. This and the numbers below are our own
/// (docs/decisions/1084-hold-ways.md).
const SPAN: f64 = 0.75;
/// A contact that fills this much of the box round it is solid: not the tips of thin ribs in a T, nor
/// the rim of a pocket, which are mostly air. Lands in one plane that fill this much of the height from
/// the lowest to the highest are held together, however high that is (see `reach`).
pub(crate) const SOLID: f64 = 0.5;
/// With less than this much material on the way from jaw to jaw, the jaws may bend a thin wall or a fin,
/// but not when `UNBROKEN` of the contact has material all the way: then there is a plate to press on.
const FILLED: f64 = 2.0 / 3.0;
const UNBROKEN: f64 = 1.0 / 3.0;
/// Jaws that touch less than this much of the part's height may let it tip.
pub const SMALL: f64 = 0.2;
/// Jaws that touch less than this much of its length do not keep the part from turning.
const SOME: f64 = 0.2;
/// A pair that holds all of the part gives way only to one with more than this many times its contact,
/// and so does a firm pair (see `Weighed`) to one that is not firm.
const WHOLE: f64 = 2.0;
/// A pair low on the part that touches `SOME` of it gives way to one that this vise cannot take now
/// (it is too far apart, or a later setup cuts it) only when that one has more than this many times
/// its contact.
const AWAY: f64 = 4.0;
/// Any other pair gives way to one that a later setup cuts only for more than this many times its
/// contact: the stock is still on that one.
const STOCK: f64 = 2.0;

/// Two faces that vise jaws could close on.
#[derive(Debug, Clone)]
pub struct Pair {
    pub faces: [usize; 2],
    /// The distance between the two faces: how far the vise must open.
    pub gap: f64,
    /// The outward normal of the first face: the jaws' closing direction.
    pub normal: V,
    /// The two faces along `normal` (second, first).
    ends: [f64; 2],
    /// Where they lie opposite each other.
    meet: Overlap,
    /// They share more than a line that rounding makes a little wider (CamCraftLabs#1201).
    opposite: bool,
    /// What lies between them there, once it is `measured`.
    between: Between,
    /// The height that the jaws touch, without the gaps, on these two faces and on those near them in
    /// the same two planes.
    pub high: f64,
    /// The stretch from the lowest to the highest of those lands, the gaps between them included:
    /// how far the grip reaches over the part (CamCraftLabs#1202).
    pub stretch: f64,
}

impl Pair {
    /// The length and the height of the box round the area where the two faces lie opposite each
    /// other, and that area.
    pub fn shared(&self) -> ([f64; 2], f64) {
        let Overlap {
            area, along, up, ..
        } = &self.meet;
        ([along[1] - along[0], up[1] - up[0]], *area)
    }

    /// Where the two faces lie opposite each other: along the jaws (`normal` x the tool direction),
    /// along the tool, and the two faces along `normal`, the second one first.
    pub(crate) fn place(&self) -> [[f64; 2]; 3] {
        [self.meet.along, self.meet.up, self.ends]
    }

    /// The pair with what lies between its faces, which takes a look at every triangle of the part.
    fn measured(mut self, brep: &Brep, d: V) -> Pair {
        let along = unit(cross(self.normal, d));
        self.between = self.meet.between(brep, (along, d), self.ends);
        self
    }

    /// The contact of the jaws when they close on this pair and on those of `all` that lie near it in
    /// the same two planes (a slot parts one side of a block into several faces).
    fn contact(&self, all: &[Pair]) -> Contact {
        let turned = |q: &Pair| dot(self.normal, q.normal) < 0.0;
        let turn = |q: &Pair, [a, b]: [f64; 2]| if turned(q) { [-b, -a] } else { [a, b] };
        let level = |q: &&Pair| {
            let ends = turn(q, q.ends);
            let planes = (0..2).all(|i| (ends[i] - self.ends[i]).abs() < TOL);
            dot(self.normal, q.normal).abs() > ALIGN && planes
        };
        let lands: Vec<&Pair> = all.iter().filter(level).collect();
        let ups = lands.iter().map(|q| q.meet.up).collect();
        let ([from, to], high) = reach(ups, self.meet.up, self.gap);
        let (mut area, mut air, mut unbroken) = (0.0, 0.0, 0.0);
        let mut touched = Vec::new();
        for q in lands {
            if q.meet.up[0] > to + TOL || q.meet.up[1] < from - TOL {
                continue;
            }
            area += q.meet.area;
            air += q.between.air;
            unbroken += q.between.unbroken;
            // The direction along the jaws turns with the normal.
            touched.extend(q.meet.low.iter().map(|low| turn(q, *low)));
        }
        let long = merged(touched).iter().map(|[a, b]| b - a).sum();
        let solid = area >= SOLID * long * (to - from);
        let backed = area - air / self.gap;
        let [alo, ahi] = self.meet.along;
        let [ulo, uhi] = self.meet.up;
        let room: f64 = (ahi - alo) * (uhi - ulo);
        let fill = if room > TOL {
            (area / room).min(1.0)
        } else {
            1.0
        };
        Contact {
            backed,
            hollow: backed < FILLED * area && unbroken < UNBROKEN * area,
            long,
            high,
            stretch: to - from,
            solid,
            fill,
        }
    }
}

/// What the jaws touch.
struct Contact {
    /// The area, less the share of the way from jaw to jaw that is air.
    backed: f64,
    /// Two thin walls or fins with air between them.
    hollow: bool,
    /// The length along the jaws, without the gaps, low on the part.
    long: f64,
    /// The height, without the gaps.
    high: f64,
    /// The stretch from the lowest to the highest land that counts, the gaps included.
    stretch: f64,
    solid: bool,
    /// How much of the box round the contact (the one the reason gives) it fills: low is a rim.
    fill: f64,
}

/// When jaws can close on a pair: in this vise, only in a larger one, or not in this setup, because
/// a later one cuts it.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
enum When {
    Now,
    Larger,
    Later,
}

/// A pair with its contact, to compare with the others.
struct Weighed<'a> {
    pair: &'a Pair,
    when: When,
    /// The contact that has material behind it.
    area: f64,
    /// The height that the jaws touch.
    high: f64,
    /// The stretch the lands that count together reach over, the gaps included.
    stretch: f64,
    /// No higher above the end that the part stands on than the jaws are apart, they touch `SOME` of
    /// the part along them.
    low: bool,
    /// There they touch `SPAN` of the part, and `SMALL` of its height, and the contact is solid.
    whole: bool,
    hollow: bool,
    /// This vise takes it, it is low, over `SMALL` of the height, and not hollow.
    firm: bool,
    /// How much of the box round its contact the contact fills (CamCraftLabs#1262).
    fill: f64,
}

impl Weighed<'_> {
    /// `other` has so much more contact that the jaws do not belong on this pair.
    fn gives_way(&self, other: &Weighed) -> bool {
        // Of two pairs of the same class, one firm and one not, the contact of the firm one counts
        // `WHOLE` times: it stays, or wins, unless the other has more than that (CamCraftLabs#1202).
        // The count is the firm pair's only while its contact fills at least as much of the box round
        // it as the other's: a pair that fills its box better and has more contact is the better grip,
        // firm or not (CamCraftLabs#1262).
        if self.when == other.when && self.firm != other.firm {
            let worth = |p: &Weighed, against: &Weighed| {
                let firm = p.firm && p.fill >= against.fill;
                p.area * if firm { WHOLE } else { 1.0 }
            };
            return worth(other, self) > worth(self, other) + TOL;
        }
        let times = match (other.when > self.when, self.whole, self.low) {
            (true, true, _) => return false,
            (true, _, true) => AWAY,
            (true, _, false) if other.when == When::Later => STOCK,
            (false, true, _) => WHOLE,
            _ => 1.0,
        };
        other.area > times * self.area + TOL
    }
}

/// Two plane faces square to the jaws' closing direction (both parallel to `d`), facing apart,
/// not cut in this setup, that share a band at least `grip` high (along `d`) and `grip` long,
/// with no part of the part beside the jaws in that band (the part does not overhang them), and
/// none of the faces `later`, which later setups cut. Of all such pairs the one that needs the
/// smallest opening, and of equal ones the one with the most contact: the one a machinist closes the
/// vise on (CamCraftLabs#1084). Two faces that share no area are no pair (CamCraftLabs#1201). A small
/// pair, such as the top of a boss or a rib and the underside of its plate, gives way to one with more
/// contact. A pair low on the part gives way to one that does not fit `vise`, or is cut later, only for
/// much more contact: the jaws can close on it. Contact counts as far as there is material behind it,
/// and two thin walls with air between them are left out when this vise takes a firm pair.
pub fn narrowest_pair(
    brep: &Brep,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
    vise: f64,
) -> Option<Pair> {
    if too_low(brep, d, cut, grip) {
        return None;
    }
    let mut all = every(brep, d, cut, grip);
    // One pair alone is taken as it is.
    if all.len() > 1 {
        all = all.into_iter().map(|p| p.measured(brep, d)).collect();
    }
    let is_later = |p: &Pair| p.faces.iter().any(|f| later.contains(f));
    let there: Vec<Pair> = all.iter().filter(|p| !is_later(p)).cloned().collect();
    let tall = extent(brep, d);
    let weigh = |pair| {
        let (when, among) = match pair {
            p if is_later(p) => (When::Later, &all),
            p if p.gap > vise + 1e-6 => (When::Larger, &there),
            _ => (When::Now, &there),
        };
        let on = pair.contact(among);
        let part = extent(brep, unit(cross(pair.normal, d)));
        let low = on.long >= SOME * part - TOL;
        let enough = on.high >= SMALL * tall - TOL;
        Weighed {
            pair,
            when,
            area: on.backed,
            high: on.high,
            stretch: on.stretch,
            low,
            whole: on.long >= SPAN * part && enough && on.solid,
            hollow: on.hollow,
            firm: when == When::Now && low && enough && !on.hollow,
            fill: on.fill,
        }
    };
    let mut pairs: Vec<Weighed> = all.iter().map(weigh).collect();
    if pairs.iter().any(|p| p.firm) {
        pairs.retain(|p| !p.hollow);
    }
    // Faces in the same two planes have the same contact: then the two that share the most of it, and
    // of equal ones (they may differ by rounding) the lowest, then the first in the file.
    let round = |x: f64| (x / TOL).round();
    let own = |p: &Weighed| round(p.pair.meet.area);
    let foot = |p: &Weighed| round(p.pair.meet.up[0]);
    pairs.sort_by(|a, b| {
        let gap = round(a.pair.gap).total_cmp(&round(b.pair.gap));
        let area = round(b.area).total_cmp(&round(a.area));
        let own = own(b).total_cmp(&own(a));
        gap.then(area).then(own).then(foot(a).total_cmp(&foot(b)))
    });
    // First the pairs that this vise takes, then those for a larger one.
    [When::Now, When::Larger].into_iter().find_map(|when| {
        let stays = |p: &&Weighed| {
            let mut away = pairs.iter().filter(|q| q.when > when);
            p.when == when && !away.any(|q| p.gives_way(q))
        };
        let left: Vec<&Weighed> = pairs.iter().filter(stays).collect();
        let held = left.iter().find(|p| !left.iter().any(|q| p.gives_way(q)));
        held.map(|p| Pair {
            high: p.high,
            stretch: p.stretch,
            ..p.pair.clone()
        })
    })
}

/// How far the jaws open at least to hold the stock that is still on the part, when no pair is finished:
/// the closest two faces that this setup leaves and that a later one cuts. The jaws close on the block
/// and not on these faces, so the two need not lie opposite each other (CamCraftLabs#1201). The plan's
/// line and the advice both ask this, so they agree.
pub fn stock_gap(
    brep: &Brep,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
    vise: f64,
) -> Option<f64> {
    if let Some(p) = narrowest_pair(brep, d, (cut, &[]), grip, vise) {
        return Some(p.gap);
    }
    if too_low(brep, d, cut, grip) {
        return None;
    }
    let all = facing(brep, d, cut, grip).into_iter();
    let still = all.filter(|p| p.faces.iter().any(|f| later.contains(f)));
    still.map(|p| p.gap).min_by(f64::total_cmp)
}

/// A small pair needs a smaller opening than `held`, the one that `narrowest_pair` found: it gave way.
pub fn gave_way(brep: &Brep, d: V, taken: &[usize], grip: f64, held: Option<&Pair>) -> bool {
    let small = |p: &Pair| held.is_none_or(|h| p.gap < h.gap - TOL);
    every(brep, d, taken, grip).iter().any(small)
}

/// A part that is lower than `grip` by the tolerance of MACH-THIN-PART gets no jaws: it sits on its
/// flat face. One with no such face keeps its pair, because the mesh of a round part is that much low.
pub fn too_low(brep: &Brep, d: V, cut: &[usize], grip: f64) -> bool {
    extent(brep, d) < grip - 1e-6 && seat(brep, d, cut, grip).is_some()
}

/// Every pair of uncut plane faces that stand along the tool and that the jaws can close on.
pub fn every(brep: &Brep, d: V, cut: &[usize], grip: f64) -> Vec<Pair> {
    let mut all = facing(brep, d, cut, grip);
    all.retain(|p| p.opposite);
    all
}

/// The same, with the pairs whose faces do not lie opposite each other: only the boxes round them do.
fn facing(brep: &Brep, d: V, cut: &[usize], grip: f64) -> Vec<Pair> {
    let sides: Vec<&Face> = planes(brep)
        .filter(|f| dot(f.normal, d).abs() < 1.0 - ALIGN && !cut.contains(&f.id))
        .collect();
    let foot = all_vertices(brep)
        .map(|v| dot(*v, d))
        .fold(f64::MAX, f64::min);
    let two = |(i, a)| {
        let others = sides[i + 1..].iter();
        others.filter_map(move |b| pair(brep, (a, b), (d, foot), grip))
    };
    sides.iter().copied().enumerate().flat_map(two).collect()
}

/// `foot` is the level along `d` of the end that the part stands on.
fn pair(brep: &Brep, (a, b): (&Face, &Face), (d, foot): (V, f64), grip: f64) -> Option<Pair> {
    if dot(a.normal, b.normal) > -ALIGN {
        return None;
    }
    let (ta, tb) = (dot(a.vertices[0], a.normal), dot(b.vertices[0], a.normal));
    if tb > ta - TOL {
        return None; // b must lie behind a: the two sides of a block
    }
    let along = unit(cross(a.normal, d));
    let (ha, hb) = (range(a, d), range(b, d));
    let (la, lb) = (range(a, along), range(b, along));
    let (h0, h1) = (ha.0.max(hb.0), ha.1.min(hb.1));
    let (l0, l1) = (la.0.max(lb.0), la.1.min(lb.1));
    let band = h1 - h0 >= grip - TOL && l1 - l0 >= grip - TOL;
    if !band || !clear(brep, d, (a.normal, [tb, ta]), h1) {
        return None;
    }
    let meet = overlap(a, b, (along, d), foot + ta - tb);
    // Faces that touch along a line share a strip of rounding error when the part is turned: a strip
    // thinner than `TOL` round the band is no area.
    let opposite = meet.area > TOL * (h1 - h0 + l1 - l0);
    Some(Pair {
        faces: [a.id, b.id],
        gap: ta - tb,
        normal: a.normal,
        ends: [tb, ta],
        between: Between::default(),
        high: meet.up[1] - meet.up[0],
        stretch: meet.up[1] - meet.up[0],
        meet,
        opposite,
    })
}

/// Below the top of the gripped band, nothing sticks out past the jaws.
fn clear(brep: &Brep, d: V, (normal, ends): (V, [f64; 2]), top: f64) -> bool {
    all_vertices(brep)
        .filter(|v| dot(**v, d) <= top + TOL)
        .all(|v| {
            let t = dot(*v, normal);
            t <= ends[1] + TOL && t >= ends[0] - TOL
        })
}

#[cfg(test)]
#[path = "pair_tests.rs"]
mod tests;
