//! The share of the stock block that the part keeps (CamCraftLabs#314, MACH-WASTE): the part's
//! volume over the volume of its smallest milling block, the least block it can be milled from.
//! Below the limit most of the block becomes chips.
//! Provenance: our own rule; the 15 % limit is the example value of CamCraftLabs#314.

use crate::brep::Brep;
use crate::geom::{add, scale, V};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::text::{f0, f1, tr};

/// Below this share of the block the part is mostly chips.
pub const MIN_KEPT: f64 = 0.15;
/// Two areas closer than this (relative) are equal.
const SAME_AREA: f64 = 1e-6;
/// A direction this close to an axis of the file lies along it, as in `stand.rs`.
const ALONG: f64 = 0.9999;

/// The axis that is vertical in the setups: the file axis that every chosen direction lies along,
/// as `Stand` finds it (CamCraftLabs#1642), else the file's Z. The block of the measure is taken
/// about that axis, so a part checked from a side gets the share of the part really rotated so
/// (CamCraftLabs#1663).
fn up_axis(setups: &[usize], directions: &[V]) -> usize {
    let along = |k: usize| {
        !setups.is_empty()
            && setups
                .iter()
                .all(|&i| directions.get(i).is_some_and(|d| d[k].abs() > ALONG))
    };
    (0..2).find(|&k| along(k)).unwrap_or(2)
}

/// The part's volume over the volume of its smallest milling block (0 to 1); None for a part
/// with no volume or no block. The block is taken about the file's Z axis.
pub fn kept(brep: &Brep) -> Option<f64> {
    kept_up(brep, 2)
}

/// [`kept`], with the block taken about the file axis `up`, which the setups stand vertical.
pub fn kept_up(brep: &Brep, up: usize) -> Option<f64> {
    let block = block_up(brep, up)?;
    (block > 0.0 && brep.volume > 0.0).then(|| (brep.volume / block).min(1.0))
}

/// The volume of the smallest block the part can be milled from with the file axis `up` vertical:
/// the least-area rectangle round the part's plan (the convex hull of its points seen along that
/// axis) times the part's extent along it (CamCraftLabs#1663). The rectangle lies along one of
/// the hull's own edges, so the block does not depend on how the part is turned about the
/// vertical axis of its setup (CamCraftLabs#1212); for a part whose plan is a rectangle it is
/// the bounding box, as before.
fn block_up(brep: &Brep, up: usize) -> Option<f64> {
    let plan = |v: V| (v[(up + 1) % 3], v[(up + 2) % 3]);
    let pts: Vec<(f64, f64)> = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| plan(*v))
        .collect();
    let hull = hull(&pts);
    let (lo, hi) = brep.bbox();
    let area = rect_area(&hull)?;
    Some(area * (hi[up] - lo[up]))
}

/// The convex hull of the points, counterclockwise (Andrew's monotone chain); two points at
/// most for a plan with no extent.
pub(crate) fn hull(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut p = pts.to_vec();
    p.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut half: Vec<(f64, f64)> = Vec::new();
    for q in &p {
        while half.len() >= 2 && cross(half[half.len() - 2], half[half.len() - 1], *q) <= 0.0 {
            half.pop();
        }
        half.push(*q);
    }
    let lower = half.len();
    for q in p.iter().rev() {
        while half.len() > lower && cross(half[half.len() - 2], half[half.len() - 1], *q) <= 0.0 {
            half.pop();
        }
        half.push(*q);
    }
    half.pop();
    half
}

/// The least area of a rectangle round the hull; 0 for a hull with no area.
fn rect_area(hull: &[(f64, f64)]) -> Option<f64> {
    if hull.len() < 3 {
        return Some(0.0);
    }
    rect_sides(hull).map(|[a, b]| a * b)
}

/// The sides of the least-area rectangle round the hull, the shorter first: one of its sides lies
/// along one of the hull's edges, so every edge is tried with all the hull's points. A right-angled
/// triangle has the same area along its legs and along its long side: of equal areas the squarer
/// rectangle counts, so rounding does not choose (CamCraftLabs#1357).
pub(crate) fn rect_sides(hull: &[(f64, f64)]) -> Option<[f64; 2]> {
    let n = hull.len();
    let mut least: Option<[f64; 2]> = None;
    for i in 0..n {
        let (x0, y0) = hull[i];
        let (x1, y1) = hull[(i + 1) % n];
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt();
        if len <= 0.0 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let (vx, vy) = (-uy, ux);
        let mut amin = f64::MAX;
        let mut amax = f64::MIN;
        let mut bmin = f64::MAX;
        let mut bmax = f64::MIN;
        for &(px, py) in hull {
            let a = px * ux + py * uy;
            let b = px * vx + py * vy;
            amin = amin.min(a);
            amax = amax.max(a);
            bmin = bmin.min(b);
            bmax = bmax.max(b);
        }
        let (a, b) = (amax - amin, bmax - bmin);
        let better = |[x, y]: [f64; 2]| {
            let (new, old) = (a * b, x * y);
            let same = (new - old).abs() <= SAME_AREA * old;
            if same { a.min(b) > x } else { new < old }
        };
        if least.is_none_or(better) {
            least = Some([a.min(b), a.max(b)]);
        }
    }
    least
}

pub fn run(p: &crate::checks::Part) -> Result<Vec<Hit>, String> {
    let up = up_axis(p.setups, &p.settings.directions);
    Ok(check_up(p.rules, p.brep, up).into_iter().collect())
}

/// MACH-WASTE when the part keeps less than `MIN_KEPT` of its block, the block taken about the
/// file's Z axis.
pub fn check(rules: &Rules, brep: &Brep) -> Option<Hit> {
    check_up(rules, brep, 2)
}

/// [`check`], with the block taken about the file axis `up`, which the setups stand vertical.
fn check_up(rules: &Rules, brep: &Brep, up: usize) -> Option<Hit> {
    let share = kept_up(brep, up)?;
    if share >= MIN_KEPT {
        return None;
    }
    // The block of the measure is the one the share was taken of, so the text is self-consistent.
    let block = block_up(brep, up)?;
    let (lo, hi) = brep.bbox();
    let at = scale(add(lo, hi), 0.5);
    let pct = share * 100.0;
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-WASTE",
            severity: None,
            what: tr!("waste.what", kept = f0(pct), chips = f0(100.0 - pct)),
            detail: tr!("place.whole", at = p3(at)),
            measure: Some((
                tr!(
                    "waste.measure",
                    part = f0(brep.volume),
                    block = f0(block),
                    percent = f1(pct)
                ),
                tr!("waste.limit", percent = f0(MIN_KEPT * 100.0)),
            )),
            extra: tr!("waste.why", chips = f0(100.0 - pct)),
            faces: Vec::new(),
            at,
        },
    ))
}
