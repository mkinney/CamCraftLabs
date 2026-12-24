//! The two faces that the jaws of a vise close on (CamCraftLabs#1084): of all the pairs that fit, the
//! smallest opening, but not the top of a small boss when the sides of the part have more contact.
//! Provenance: our own geometry (docs/decisions/1084-hold-ways.md).

use crate::brep::{Brep, Face};
use crate::geom::{V, cross, dot, unit};
use crate::plan::{all_vertices, planes, range, seat};
use crate::sizes::extent;

/// Normals within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;
/// Positions within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// Jaws that touch this much of the part along their length, low on it, hold all of it: not a boss on
/// it, nor a rib across it. This and the numbers below are our own
/// (docs/decisions/1084-hold-ways.md).
const SPAN: f64 = 0.75;
/// Jaws that touch less than this much of it do not keep the part from turning.
const SOME: f64 = 0.2;
/// A pair that holds all of the part gives way only to one with more than this many times its contact.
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
    /// The band that they share, along the jaws and along the tool.
    along: [f64; 2],
    up: [f64; 2],
}

impl Pair {
    /// The length and the height that the two faces share.
    pub fn shared(&self) -> [f64; 2] {
        [self.along[1] - self.along[0], self.up[1] - self.up[0]]
    }

    /// The area that the jaws touch when they close on this pair and on those of `all` that lie in
    /// the same two planes (a slot parts one side of a block into several faces), and the length
    /// that they touch along the jaws, without the gaps.
    fn contact(&self, all: &[Pair]) -> (f64, f64) {
        let (mut area, mut touched) = (0.0, Vec::new());
        for q in all {
            let same = dot(self.normal, q.normal);
            let turn = |[a, b]: [f64; 2]| if same < 0.0 { [-b, -a] } else { [a, b] };
            // The direction along the jaws turns with the normal.
            let (ends, along) = (turn(q.ends), turn(q.along));
            if same.abs() > ALIGN && (0..2).all(|i| (ends[i] - self.ends[i]).abs() < TOL) {
                let [long, high] = q.shared();
                area += long * high;
                touched.push(along);
            }
        }
        touched.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let (mut long, mut to) = (0.0, f64::MIN);
        for [a, b] in touched {
            long += (b - a.max(to)).max(0.0);
            to = to.max(b);
        }
        (area, long)
    }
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
    area: f64,
    /// The band starts no higher above the end that the part stands on than the jaws are apart, and
    /// touches `SOME` of the part along them.
    low: bool,
    /// It is low, and touches `SPAN` of the part along the jaws.
    whole: bool,
}

impl Weighed<'_> {
    /// `other` has so much more contact that the jaws do not belong on this pair.
    fn gives_way(&self, other: &Weighed) -> bool {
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
/// vise on (CamCraftLabs#1084). A small pair, such as the top of a boss or a rib and the underside
/// of its plate, gives way to one with more contact. A pair low on the part gives way to one that does
/// not fit `vise`, or is cut later, only for much more contact: the jaws can close on it.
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
    let all = every(brep, d, cut, grip);
    let is_later = |p: &Pair| p.faces.iter().any(|f| later.contains(f));
    let there: Vec<Pair> = all.iter().filter(|p| !is_later(p)).cloned().collect();
    let foot = all_vertices(brep)
        .map(|v| dot(*v, d))
        .fold(f64::MAX, f64::min);
    let weigh = |pair| {
        let (when, among) = match pair {
            p if is_later(p) => (When::Later, &all),
            p if p.gap > vise + 1e-6 => (When::Larger, &there),
            _ => (When::Now, &there),
        };
        let (area, long) = pair.contact(among);
        let part = extent(brep, unit(cross(pair.normal, d)));
        let low = pair.up[0] - foot <= pair.gap + TOL && long >= SOME * part - TOL;
        let whole = low && long >= SPAN * part;
        Weighed {
            pair,
            when,
            area,
            low,
            whole,
        }
    };
    let mut pairs: Vec<Weighed> = all.iter().map(weigh).collect();
    // Faces in the same two planes have the same contact: then the two that share the most of it, and
    // of equal ones (they may differ by rounding) the first in the file.
    let round = |x: f64| (x / TOL).round();
    let own = |p: &Weighed| round(p.pair.shared().iter().product());
    pairs.sort_by(|a, b| {
        let gap = round(a.pair.gap).total_cmp(&round(b.pair.gap));
        let area = round(b.area).total_cmp(&round(a.area));
        gap.then(area).then(own(b).total_cmp(&own(a)))
    });
    // First the pairs that this vise takes, then those for a larger one.
    [When::Now, When::Larger].into_iter().find_map(|when| {
        let stays = |p: &&Weighed| {
            let mut away = pairs.iter().filter(|q| q.when > when);
            p.when == when && !away.any(|q| p.gives_way(q))
        };
        let left: Vec<&Weighed> = pairs.iter().filter(stays).collect();
        let held = left.iter().find(|p| !left.iter().any(|q| p.gives_way(q)));
        held.map(|p| p.pair.clone())
    })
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
    let sides: Vec<&Face> = planes(brep)
        .filter(|f| dot(f.normal, d).abs() < 1.0 - ALIGN && !cut.contains(&f.id))
        .collect();
    let two = |(i, a)| {
        sides[i + 1..]
            .iter()
            .filter_map(move |b| pair(a, b, d, grip))
    };
    let all = sides.iter().copied().enumerate().flat_map(two);
    all.filter(|p| clear(brep, d, p)).collect()
}

fn pair(a: &Face, b: &Face, d: V, grip: f64) -> Option<Pair> {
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
    (h1 - h0 >= grip - TOL && l1 - l0 >= grip - TOL).then_some(Pair {
        faces: [a.id, b.id],
        gap: ta - tb,
        normal: a.normal,
        ends: [tb, ta],
        along: [l0, l1],
        up: [h0, h1],
    })
}

/// Below the top of the gripped band, nothing sticks out past the jaws.
fn clear(brep: &Brep, d: V, p: &Pair) -> bool {
    all_vertices(brep)
        .filter(|v| dot(**v, d) <= p.up[1] + TOL)
        .all(|v| {
            let t = dot(*v, p.normal);
            t <= p.ends[1] + TOL && t >= p.ends[0] - TOL
        })
}
