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
/// Jaws that touch this much of the part along their length hold all of it, not a boss on it. Our
/// own number (docs/decisions/1084-hold-ways.md).
const SPAN: f64 = 0.75;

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
    /// along the jaws from the first of them to the last.
    fn contact(&self, all: &[Pair]) -> (f64, f64) {
        let (mut area, mut lo, mut hi) = (0.0, f64::MAX, f64::MIN);
        for q in all {
            let same = dot(self.normal, q.normal);
            let turn = |[a, b]: [f64; 2]| if same < 0.0 { [-b, -a] } else { [a, b] };
            let (ends, along) = (turn(q.ends), turn(q.along));
            if same.abs() > ALIGN && (0..2).all(|i| (ends[i] - self.ends[i]).abs() < TOL) {
                let [long, high] = q.shared();
                area += long * high;
                (lo, hi) = (lo.min(along[0]), hi.max(along[1]));
            }
        }
        (area, hi - lo)
    }
}

/// Two plane faces square to the jaws' closing direction (both parallel to `d`), facing apart,
/// not cut in this setup, that share a band at least `grip` high (along `d`) and `grip` long,
/// with no part of the part beside the jaws in that band (the part does not overhang them). Of
/// all such pairs the one that needs the smallest opening, and of equal ones the longest: the one
/// a machinist closes the vise on (CamCraftLabs#1084). A small pair, such as the top of a boss and
/// the underside of its plate, gives way to one with more contact: it touches less than `SPAN` of the
/// part along the jaws. None of the faces `later` either, which later setups cut; a small pair gives
/// way to those too when they have more than twice its contact, because the stock is still on them.
pub fn narrowest_pair(
    brep: &Brep,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
) -> Option<Pair> {
    if too_low(brep, d, cut, grip) {
        return None;
    }
    let all = every(brep, d, cut, grip);
    let mut there = all.clone();
    there.retain(|p| !p.faces.iter().any(|f| later.contains(f)));
    let most = |of: &[Pair]| of.iter().map(|p| p.contact(of).0).fold(0.0, f64::max);
    let least = most(&there).max(most(&all) / 2.0);
    // Sizes that differ only by rounding are equal: then the first pair in the file.
    let round = |x: f64| (x / TOL).round();
    there.sort_by(|a, b| {
        let gap = round(a.gap).total_cmp(&round(b.gap));
        gap.then(round(b.shared()[0]).total_cmp(&round(a.shared()[0])))
    });
    let large = |p: &&Pair| {
        let (area, long) = p.contact(&there);
        area >= least - TOL || long >= SPAN * extent(brep, unit(cross(p.normal, d)))
    };
    there.iter().find(large).cloned()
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
