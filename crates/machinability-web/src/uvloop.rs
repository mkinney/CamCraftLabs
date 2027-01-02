//! Boundary loops in a face's (u, v) plane for the mesher (mesh.rs): extra points on long
//! segments, the even-odd inside test and the distance to the boundary.
//! Provenance: our own code on textbook plane geometry.

use crate::mesh::Chart;
use machinability::geom::{V, add, len, scale, sub};

/// The 3D points of a boundary loop and their (u, v), in step.
pub type LoopUv = (Vec<V>, Vec<(f64, f64)>);

/// True when the iso-line of the box at `fixed` (a v value when `along_u`, else a u value)
/// is one 3D point: a pole, as at the tip of a B-spline side shrunk to a point.
fn collapsed(
    chart: &dyn Chart,
    lo: (f64, f64),
    hi: (f64, f64),
    fixed: f64,
    along_u: bool,
    tol: f64,
) -> bool {
    let (a, b) = if along_u { (lo.0, hi.0) } else { (lo.1, hi.1) };
    if b - a <= 1e-9 {
        return false;
    }
    let at = |t: f64| {
        if along_u {
            chart.point(t, fixed)
        } else {
            chart.point(fixed, t)
        }
    };
    let p0 = at(a);
    [0.25, 0.5, 0.75, 1.0]
        .iter()
        .all(|f| len(sub(at(a + (b - a) * f), p0)) <= tol)
}

/// A boundary loop (3D points and their (u, v), in step) that closes in (u, v), or None when it
/// ends a period away from its start: it goes round a closed surface and no seam edge brings it
/// back. A loop that passes a pole (the tip of a drill point, #668) may be cut there, because the
/// parameter round the pole has no meaning at it: the loop then starts after the pole and ends on
/// it, and `open_poles` joins the two sides.
pub fn closed_loop(chart: &dyn Chart, mut lp: Vec<V>, mut uvs: Vec<(f64, f64)>) -> Option<LoopUv> {
    let (pu, pv) = chart.periods();
    for (period, along_u) in [(pu, true), (pv, false)] {
        let Some(period) = period.filter(|p| *p > 0.0) else {
            continue;
        };
        let of = |q: &(f64, f64)| if along_u { q.0 } else { q.1 };
        let wraps = match (uvs.first(), uvs.last()) {
            (Some(f), Some(l)) => (of(f) - of(l)).abs() > 0.5 * period,
            _ => false,
        };
        if !wraps {
            continue;
        }
        let pole = uvs.iter().position(|&(u, v)| {
            let (hi, fixed) = if along_u {
                ((u + period, v), v)
            } else {
                ((u, v + period), u)
            };
            collapsed(chart, (u, v), hi, fixed, along_u, 1e-6)
        })?;
        let n = lp.len().min(uvs.len());
        lp.rotate_left((pole + 1) % n);
        uvs.rotate_left((pole + 1) % n);
        for i in 1..n {
            let near = of(&uvs[i - 1]);
            let q = &mut uvs[i];
            let x = if along_u { &mut q.0 } else { &mut q.1 };
            *x += ((near - *x) / period).round() * period;
        }
    }
    Some((lp, uvs))
}

/// A loop with each point that sits on a pole opened into two points along the collapsed
/// iso-line, at the (u or v) of its neighbour before and after: the loop then goes round the
/// face's whole (u, v) region, not across it (CamCraftLabs#258). The 3D point is kept for both.
pub fn open_poles(
    chart: &dyn Chart,
    lp: &[V],
    uvs: &[(f64, f64)],
    lo: (f64, f64),
    hi: (f64, f64),
    tol: f64,
) -> LoopUv {
    let n = lp.len().min(uvs.len());
    let (mut pts, mut qs) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        let (q, prev, next) = (uvs[i], uvs[(i + n - 1) % n], uvs[(i + 1) % n]);
        let pair = if collapsed(chart, lo, hi, q.1, true, tol) {
            Some(((prev.0, q.1), (next.0, q.1)))
        } else if collapsed(chart, lo, hi, q.0, false, tol) {
            Some(((q.0, prev.1), (q.0, next.1)))
        } else {
            None
        };
        match pair {
            Some((a, b)) if a != b => {
                pts.extend([lp[i], lp[i]]);
                qs.extend([a, b]);
            }
            _ => {
                pts.push(lp[i]);
                qs.push(q);
            }
        }
    }
    (pts, qs)
}

/// Puts every loop into the widest loop's range along each coordinate the surface repeats on:
/// the loops are unrolled one by one from a point of the first loop, and a loop that lies
/// further than half a period from that point lands outside the band the face is unrolled to,
/// where its triangles are dropped and the opening it marks stays covered (a hole into a cross
/// bore whose seam is on the other side, CamCraftLabs#1650). The widest loop is the reference and
/// not the first: the bounds of a STEP face are a set, and the outer one may come after an
/// opening. A loop that already lies within the range keeps its place.
pub fn align(uvs: &mut [Vec<(f64, f64)>], periods: (Option<f64>, Option<f64>)) {
    if uvs.len() < 2 {
        return;
    }
    for (along_u, period) in [(true, periods.0), (false, periods.1)] {
        let Some(period) = period.filter(|p| *p > 0.0) else {
            continue;
        };
        // The range of every loop along this coordinate, in one pass of its own, so that no
        // borrow of `uvs` is left when the loops are shifted below.
        let ranges: Vec<(f64, f64)> = uvs.iter().map(|lp| loop_range(lp, along_u)).collect();
        let wider = |w: (f64, f64), r: (f64, f64)| if r.1 - r.0 > w.1 - w.0 { r } else { w };
        let (lo, hi) = ranges.iter().copied().fold(ranges[0], wider);
        let middle = (lo + hi) / 2.0;
        for (i, lp) in uvs.iter_mut().enumerate() {
            let (mn, mx) = ranges[i];
            let centre = (mn + mx) / 2.0;
            // The whole periods that bring the loop's middle to the widest loop's middle, and the
            // one beside them: the one with the least of the loop outside the range, and of
            // those the nearest to where the loop was.
            let near = ((middle - centre) / period).round() as isize;
            let mut best = (f64::MAX, 0isize);
            // The whole periods beside the one that brings the middle to the middle, and the
            // shift of none: a loop that already lies within the range must never be moved.
            for k in std::iter::once(0isize).chain(near.saturating_sub(1)..=near + 1) {
                let (a, b) = (mn + k as f64 * period, mx + k as f64 * period);
                let out = (lo - a).max(0.0) + (b - hi).max(0.0);
                if out < best.0 - 1e-9 || ((out - best.0).abs() <= 1e-9 && k.abs() < best.1.abs()) {
                    best = (out, k);
                }
            }
            if best.1 != 0 {
                let shift = best.1 as f64 * period;
                for q in lp.iter_mut() {
                    if along_u {
                        q.0 += shift;
                    } else {
                        q.1 += shift;
                    }
                }
            }
        }
    }
}

/// The least and the greatest of a loop's `u` (or `v`, when `along_u` is false).
fn loop_range(lp: &[(f64, f64)], along_u: bool) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for q in lp {
        let x = if along_u { q.0 } else { q.1 };
        lo = lo.min(x);
        hi = hi.max(x);
    }
    (lo, hi)
}

/// A segment whose (u, v) length is within [`NOISE`] of a whole number of grid steps is that
/// whole number: rounding noise must not turn a ratio of 1 into 2 parts and put a point half way
/// along the chord of a boundary step (CamCraftLabs#1081).
const NOISE: f64 = 1e-9;

/// A closed loop (3D points and their (u, v), in step) with extra points on each segment so
/// that no segment is longer than the grid steps in (u, v); the new points are on the segment's
/// straight chord in 3D and in (u, v) (CamCraftLabs#258) -- the chord, not the surface: a point
/// of one face's boundary is a point of the neighbour's, so the faces meet without a gap
/// (tests/fine_mesh.rs of machinability-web). On a freeform face a segment that is a whole number
/// of steps within [`NOISE`] keeps its points: rounding noise must not turn a ratio of 1 into 2
/// parts and put a point half way along the chord of a boundary step (CamCraftLabs#1081). The mesh
/// of a cone, a sphere or a torus stays as it was: nothing is fitted to its points where the file
/// gives the surface, and another mesh moves the wall measures that lie next to a limit.
pub fn densify(
    lp: &[V],
    uvs: &[(f64, f64)],
    (ustep, vstep): (Option<f64>, Option<f64>),
    freeform: bool,
) -> LoopUv {
    let noise = if freeform { NOISE } else { 0.0 };
    let (mut pts, mut qs) = (Vec::new(), Vec::new());
    for i in 0..lp.len().min(uvs.len()) {
        let j = (i + 1) % lp.len();
        let (a, b, qa, qb) = (lp[i], lp[j], uvs[i], uvs[j]);
        let parts = |d: f64, s: Option<f64>| {
            s.filter(|s| *s > 0.0)
                .map_or(1.0, |s| ((d.abs() / s) - noise).ceil().max(1.0))
        };
        let n = parts(qb.0 - qa.0, ustep)
            .max(parts(qb.1 - qa.1, vstep))
            .clamp(1.0, 400.0) as usize;
        for k in 0..n {
            let t = k as f64 / n as f64;
            pts.push(add(a, scale(sub(b, a), t)));
            qs.push((qa.0 + (qb.0 - qa.0) * t, qa.1 + (qb.1 - qa.1) * t));
        }
    }
    (pts, qs)
}

/// Even-odd point-in-polygon test over all loops.
pub fn inside(loops: &[Vec<(f64, f64)>], p: (f64, f64)) -> bool {
    let mut odd = false;
    for lp in loops {
        for i in 0..lp.len() {
            let (a, b) = (lp[i], lp[(i + 1) % lp.len()]);
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                odd = !odd;
            }
        }
    }
    odd
}

/// Distance from a point to the nearest boundary segment.
pub fn clearance(loops: &[Vec<(f64, f64)>], p: (f64, f64)) -> f64 {
    let mut best = f64::MAX;
    for lp in loops {
        for i in 0..lp.len() {
            let (a, b) = (lp[i], lp[(i + 1) % lp.len()]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (qx, qy) = (a.0 + t * dx - p.0, a.1 + t * dy - p.1);
            best = best.min((qx * qx + qy * qy).sqrt());
        }
    }
    best
}

/// Grid values strictly between `lo` and `hi`; with `ends`, also `lo` and `hi` (a grid line in
/// the other direction then has points on the edge of the box, which the clearance test drops).
pub fn grid(lo: f64, hi: f64, step: Option<f64>, ends: bool) -> Vec<f64> {
    let Some(step) = step.filter(|s| *s > 0.0) else {
        return if ends { vec![lo, hi] } else { Vec::new() };
    };
    let n = (((hi - lo) / step).ceil() as usize).clamp(1, 400);
    (0..=n)
        .map(|i| lo + (hi - lo) * i as f64 / n as f64)
        .filter(|x| ends || (*x > lo && *x < hi))
        .collect()
}
