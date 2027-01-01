//! A face that is a whole closed surface (CamCraftLabs#1630): a full sphere or a full ring has no
//! boundary, or only a point of it, because the surface ends nowhere. Its region in (u, v) is then
//! the whole range of the surface, and the two sides where the range meets itself get the same
//! points.
//! Provenance: our own code on textbook surface geometry (ISO 10303-42 has the parameters).

use crate::mesh::Chart;
use crate::uvloop::LoopUv;
use machinability::geom::{V, len, sub};

type Uv = (f64, f64);

/// Two points of the surface closer than this share of its size are one point.
const SAME: f64 = 1e-6;
/// Points of each side of the range that are compared.
const LOOKS: usize = 8;
/// The most points along one side.
const MOST: usize = 400;

/// The boundary of the whole range of a closed surface, with points at the steps of the face's grid
/// for the deflection `tol`. None when the surface has an end, so that a face on it needs a boundary.
pub fn range_loop(chart: &dyn Chart, tol: f64) -> Option<LoopUv> {
    let (lo, hi) = chart.range()?;
    let at = |s: f64, t: f64| (lo.0 + (hi.0 - lo.0) * s, lo.1 + (hi.1 - lo.1) * t);
    let point = |s: f64, t: f64| {
        let (u, v) = at(s, t);
        chart.point(u, v)
    };
    let looks = || (0..=LOOKS).map(|i| i as f64 / LOOKS as f64);
    let middle = point(0.5, 0.5);
    let all = looks().flat_map(|s| looks().map(move |t| (s, t)));
    let size = all
        .map(|(s, t)| len(sub(point(s, t), middle)))
        .fold(0.0, f64::max);
    if !(size.is_finite() && size > 0.0) {
        return None;
    }
    let same = |a: V, b: V| len(sub(a, b)) <= SAME * size;
    let closes = |side: &dyn Fn(f64, f64) -> V| {
        let meets = looks().all(|x| same(side(0.0, x), side(1.0, x)));
        let pole = |end: f64| looks().all(|x| same(side(end, x), side(end, 0.0)));
        meets || pole(0.0) && pole(1.0)
    };
    if !closes(&|e, x| point(e, x)) || !closes(&|e, x| point(x, e)) {
        return None;
    }
    let lay = chart.layout(lo, hi, tol);
    let steps = |span: f64, step: Option<f64>| {
        let n = step.map_or(1.0, |s| (span / s).round());
        (n as usize).clamp(3, MOST)
    };
    let (nu, nv) = (steps(hi.0 - lo.0, lay.ustep), steps(hi.1 - lo.1, lay.vstep));
    let part = |i: usize, n: usize| i as f64 / n as f64;
    let mut round: Vec<(f64, f64)> = (0..nu).map(|i| (part(i, nu), 0.0)).collect();
    round.extend((0..nv).map(|j| (1.0, part(j, nv))));
    round.extend((0..nu).map(|i| (1.0 - part(i, nu), 1.0)));
    round.extend((0..nv).map(|j| (0.0, 1.0 - part(j, nv))));
    let uvs: Vec<Uv> = round.iter().map(|&(s, t)| at(s, t)).collect();
    let points = uvs.iter().map(|&(u, v)| chart.point(u, v)).collect();
    Some((points, uvs))
}
