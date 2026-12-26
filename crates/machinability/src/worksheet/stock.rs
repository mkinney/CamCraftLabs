//! The material and the bar to buy for the Make it page (CamCraftLabs#1295): at most three
//! questions pick a material of the short list, and the bar is the next size of a stock list that
//! leaves enough under the part to hold it by.
//! Provenance: the choice and the extra sizes are our own shop practice; the bar sizes are the
//! table's, with their source.

use super::table::{Bars, Row, inch};
use super::{Answers, Line};
use crate::brep::{Brep, Face};
use crate::geom::{V, cross, dot, sub};
use crate::material;
use crate::text::{f0, f1, t, tr};
use serde::Serialize;
use std::f64::consts::{FRAC_PI_2, TAU};

/// What the first clamping needs over the size of the part, in mm; all are our own choice. The top
/// is cut clean by `SKIM`; under the part `CLEAR` stays free above the jaws, and at least `HELD`
/// (or a quarter of the part's height) sits in them; `SIDE` is there to cut off at both sides.
pub const SKIM: f64 = 0.5;
pub const CLEAR: f64 = 2.5;
pub const HELD: f64 = 8.0;
const SIDE: f64 = 3.0;
/// Two round faces whose middle and radius differ by less, in mm, are one round side.
const SAME_RIM: f64 = 1e-3;

/// The block that the part is cut from, in mm: `height` along the tool of the first clamping.
#[derive(Debug, Clone, Serialize)]
pub struct Stock {
    pub height: f64,
    pub width: f64,
    pub length: f64,
    /// The bar to buy, thickness and width in inches; none when no list of sizes was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar_in: Option<[f64; 2]>,
    /// How much of the block becomes chips, in percent.
    pub chips_percent: f64,
    /// How much of the block is under the part after the top is cut clean.
    pub foot: f64,
}

/// The material that the answers point to; an answer that is not there counts as no.
pub fn choose(a: &Answers) -> &'static str {
    let yes = |x: Option<bool>| x == Some(true);
    match (yes(a.slide), yes(a.load), yes(a.wet)) {
        (true, true, _) => "brass-c360",
        (true, false, _) => "acetal",
        (false, true, true) => "stainless-304",
        (false, true, false) => "steel-1018",
        (false, false, _) => "aluminum-6061",
    }
}

/// Up to whole mm; the rounding of a part that was turned adds none.
fn whole(x: f64) -> f64 {
    (x - 1e-6).ceil()
}

/// The block for a part of `size` (X, Y, Z) with the first tool along the axis `up`.
pub fn block(brep: &Brep, size: V, up: usize, bars: Option<&Bars>) -> Stock {
    let tall = size[up];
    let mut plan = [size[(up + 1) % 3], size[(up + 2) % 3]];
    plan.sort_by(f64::total_cmp);
    let need = tall + SKIM + CLEAR + HELD.max(tall / 4.0);
    let (narrow, length) = (plan[0] + SIDE, whole(plan[1] + SIDE));
    // The bar with the least material, lying flat or on its edge.
    let mut best: Option<([f64; 2], f64, f64)> = None;
    for bar in bars.iter().flat_map(|b| &b.sizes) {
        for &wide in &bar.wide {
            let (t, w) = (bar.thick * 25.4, wide * 25.4);
            for (h, across) in [(t, w), (w, t)] {
                let fits = h >= need - 1e-6 && across >= narrow - 1e-6;
                if fits && best.is_none_or(|(_, bh, bw)| h * across < bh * bw - 1e-6) {
                    best = Some(([bar.thick, wide], h, across));
                }
            }
        }
    }
    let (height, width) = best.map_or((whole(need), whole(narrow)), |(_, h, w)| (h, w));
    let chips = 100.0 * (1.0 - brep.volume / (height * width * length)).clamp(0.0, 1.0);
    let short = |x: f64| (x * 100.0).round() / 100.0;
    Stock {
        height: short(height),
        width: short(width),
        length,
        bar_in: best.map(|(b, _, _)| b),
        chips_percent: short(chips),
        foot: short(height - SKIM - tall),
    }
}

/// The lines of the page about the material and the stock.
pub fn lines((id, row): (&str, Option<&Row>), a: &Answers, s: &Stock) -> Result<Vec<Line>, String> {
    let name = material::lookup(id)?.1.name;
    let reason = row.map_or(String::new(), |r| r.reason.clone());
    let mut out = vec![Line {
        text: tr!("worksheet.material", material = name, reason = reason)
            .trim()
            .to_string(),
        why: if a.any() {
            let say = |x: Option<bool>| {
                t(match x {
                    Some(true) => "worksheet.yes",
                    Some(false) => "worksheet.no",
                    None => "worksheet.not_said",
                })
            };
            tr!(
                "worksheet.material.asked",
                load = say(a.load),
                wet = say(a.wet),
                slide = say(a.slide)
            )
        } else {
            t("worksheet.material.given").into()
        },
        source: row.map(|r| r.reason_source.clone()),
        ..Line::default()
    }];
    let (h, w, l) = (f1(s.height), f1(s.width), f0(s.length));
    let bars = row.and_then(|r| r.bars.as_ref());
    out.push(Line {
        text: match s.bar_in {
            Some([thick, wide]) => tr!(
                "worksheet.stock.bar",
                thick = inch(thick),
                wide = inch(wide),
                length = l,
                chips = f0(s.chips_percent)
            ),
            None => tr!(
                "worksheet.stock.block",
                height = h,
                width = w,
                length = l,
                chips = f0(s.chips_percent)
            ),
        },
        why: tr!(
            "worksheet.stock.why",
            height = h,
            width = w,
            foot = f1(s.foot)
        ),
        source: bars
            .filter(|_| s.bar_in.is_some())
            .map(|b| b.source.clone()),
        ..Line::default()
    });
    Ok(out)
}

/// The size of the part. The points of the file sit a little inside a round side, since they are
/// joined by straight lines, so a round side counts with its radius where the file has it.
pub fn full_size(brep: &Brep) -> V {
    let (lo, hi) = full_box(brep);
    sub(hi, lo)
}

/// The top of the part along `d`, in the same way.
pub fn level(brep: &Brep, d: V) -> f64 {
    let (lo, hi) = full_box(brep);
    (0..3).map(|k| (d[k] * lo[k]).max(d[k] * hi[k])).sum()
}

fn full_box(brep: &Brep) -> (V, V) {
    let (mut lo, mut hi) = brep.bbox();
    for rim in rims(brep) {
        for side in reached(brep, &rim) {
            let k = side % 2;
            if side < 2 {
                hi[k] = hi[k].max(rim.c[k] + rim.r);
            } else {
                lo[k] = lo[k].min(rim.c[k] - rim.r);
            }
        }
    }
    for f in brep.faces.iter().filter(|f| f.concave == Some(false)) {
        let (Some(axis), Some(c), Some(r)) = (f.axis, f.origin, f.radius) else {
            continue;
        };
        // An upright one is one of the rims above.
        if f.kind != "cylinder" || is_upright(axis) {
            continue;
        }
        for k in (0..3).filter(|&k| axis[k].abs() < 1e-6) {
            let mut across = [0.0; 3];
            across[k] = 1.0;
            let along = cross(axis, across);
            for side in [-1.0, 1.0] {
                // The face goes past its outermost line only with points on both sides of it.
                let out = f.vertices.iter().map(|v| sub(*v, c));
                let out = out.filter(|q| q[k] * side > 0.0).map(|q| dot(q, along));
                let (a, b) = out.fold((0.0_f64, 0.0_f64), |(a, b), x| (a.min(x), b.max(x)));
                if a < -1e-6 && b > 1e-6 {
                    lo[k] = lo[k].min(c[k] + side * r);
                    hi[k] = hi[k].max(c[k] + side * r);
                }
            }
        }
    }
    (lo, hi)
}

fn is_upright(axis: V) -> bool {
    axis[0].hypot(axis[1]) < 1e-6
}

/// A round side about an upright axis, seen from above: its middle and radius, and the points on it.
struct Rim {
    c: V,
    r: f64,
    points: Vec<V>,
}

/// The upright round sides; one that is cut into several faces, as by slots, is one again.
fn rims(brep: &Brep) -> Vec<Rim> {
    let mut out: Vec<Rim> = Vec::new();
    let round = |f: &&Face| f.kind == "cylinder" && f.concave == Some(false);
    for f in brep.faces.iter().filter(round) {
        let (Some(axis), Some(c), Some(r)) = (f.axis, f.origin, f.radius) else {
            continue;
        };
        if !is_upright(axis) {
            continue;
        }
        let same = |x: &&mut Rim| {
            (x.c[0] - c[0]).hypot(x.c[1] - c[1]) < SAME_RIM && (x.r - r).abs() < SAME_RIM
        };
        match out.iter_mut().find(same) {
            Some(rim) => rim.points.extend(&f.vertices),
            None => out.push(Rim {
                c,
                r,
                points: f.vertices.clone(),
            }),
        }
    }
    out
}

/// The sides of the part (0 to 3: +X, +Y, -X, -Y) that a round side of it reaches, also over a notch
/// or a slot in it: the part is as large there as its round, however it is turned (CamCraftLabs#1357). A flat cut
/// on the round is no slot: there the part is smaller.
fn reached(brep: &Brep, rim: &Rim) -> Vec<usize> {
    let at = |v: &V| (v[1] - rim.c[1]).atan2(v[0] - rim.c[0]);
    let mut round: Vec<f64> = rim.points.iter().map(at).collect();
    round.sort_by(f64::total_cmp);
    let first = round.first().map(|a| a + TAU);
    round.extend(first);
    let gap = |k: &usize| {
        let d = *k as f64 * FRAC_PI_2;
        let holds = |w: &&[f64], a: f64| (a - w[0]).rem_euclid(TAU) <= w[1] - w[0];
        let Some(w) = round.windows(2).find(|w| holds(w, d)) else {
            return false;
        };
        // All of the round lies behind a flat cut on it, but on both sides of the wall of a slot.
        let flat = |f: &&Face| {
            f.kind == "plane"
                && f.normal[0].hypot(f.normal[1]) > 1e-6
                && holds(&w, f.normal[1].atan2(f.normal[0]))
                && f.origin.is_some_and(|o| {
                    let behind = |v: &V| dot(sub(*v, o), f.normal) <= 1e-3;
                    rim.points.iter().all(behind)
                })
        };
        w[1] - w[0] <= FRAC_PI_2 + 1e-6 && !brep.faces.iter().any(|f| flat(&f))
    };
    (0..4).filter(gap).collect()
}
