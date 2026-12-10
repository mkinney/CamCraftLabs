//! Boundary loops in a face's (u, v) plane for the mesher (mesh.rs): extra points on long
//! segments, the even-odd inside test and the distance to the boundary.
//! Provenance: our own code on textbook plane geometry.

use crate::mesh::Chart;
use machinability::geom::{V, add, len, scale, sub};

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
) -> (Vec<V>, Vec<(f64, f64)>) {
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

/// A closed loop (3D points and their (u, v), in step) with extra points on each segment so
/// that no segment is longer than the grid steps in (u, v); the new points are on the segment's
/// straight chord in 3D and in (u, v) (CamCraftLabs#258).
pub fn densify(
    lp: &[V],
    uvs: &[(f64, f64)],
    ustep: Option<f64>,
    vstep: Option<f64>,
) -> (Vec<V>, Vec<(f64, f64)>) {
    let (mut pts, mut qs) = (Vec::new(), Vec::new());
    for i in 0..lp.len().min(uvs.len()) {
        let j = (i + 1) % lp.len();
        let (a, b, qa, qb) = (lp[i], lp[j], uvs[i], uvs[j]);
        let parts =
            |d: f64, s: Option<f64>| s.filter(|s| *s > 0.0).map_or(1.0, |s| (d.abs() / s).ceil());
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
