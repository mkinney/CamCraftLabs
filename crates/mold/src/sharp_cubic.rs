//! The curve that a freeform face follows across its edge, from the edge point and three to five
//! mesh points of successive rows in the plane across the edge: a polynomial of one degree per
//! point (a cubic through three, a quartic through four, a quintic through five), fitted in the
//! frame of the edge's direction on the other face, or in the frame in which it leaves the edge
//! flat (CamCraftLabs#1078).
//! Provenance: our own geometry (Gaussian elimination, the secant rule) on the B-rep of
//! machinability's reader.

use crate::sharp::{AGREE, COLLINEAR};
use machinability::geom::{V, add, cross, dot, len, scale, unit};

/// At most this many secant steps to the frame in which the curve leaves the edge flat.
const FITS: usize = 50;
/// The curve leaves the edge flat when its angle to the frame is below this (radians).
const TURN: f64 = 1e-12;
/// At most this many points: a quintic.
pub(crate) const MOST: usize = 5;

/// The direction at the origin, and the radius there, of the curve through the origin and the
/// points `ps` of the plane square to `t`, nearest first ([`poly_along`]). It is fitted along
/// `frame` when one is given: the edge's direction on the other face, so that a tangent end
/// leaves it flat and a crease leaves it at its angle. Without one, in the frame in which the
/// curve leaves the origin flat, found by the secant rule on its angle from the chord, to
/// convergence; plain refits along each new direction swing round it (CamCraftLabs#1078).
///
/// None, so that the circle stays, when:
/// - no such frame is found;
/// - with four points or more, the curve through all but the furthest leaves the origin in
///   another direction (by more than [`AGREE`]): the furthest row then shows a bend that the
///   nearer ones do not, and a curve of yet one degree more might read it otherwise;
/// - the curve changes its bend between the edge and the furthest point: a bend of a higher order
///   of the true face makes such a curve of a tangent end, and its slope at the edge says nothing.
pub(crate) fn fit_curve(ps: &[V], t: V, frame: Option<V>) -> Option<(V, Option<f64>)> {
    let far = *ps.last()?;
    let fit = |ps: &[V]| match frame {
        Some(d) => poly_along(ps, t, if dot(d, far) < 0.0 { scale(d, -1.0) } else { d }),
        None => flat_fit(ps, t),
    };
    let all = fit(ps)?;
    if ps.len() > 3 {
        let fewer = fit(ps.get(..ps.len() - 1)?)?;
        if len(cross(unit(all.along()), unit(fewer.along()))) > AGREE {
            return None;
        }
    }
    // h''(s) = sum k (k - 1) c_k s^(k - 2), at the edge and at the furthest point.
    let bend_at = |s: f64| -> f64 {
        (2..=all.c.len())
            .map(|k| (k * (k - 1)) as f64 * all.c[k - 1] * s.powi(k as i32 - 2))
            .sum()
    };
    let (start, end) = (bend_at(0.0), bend_at(all.reach));
    if start * end < 0.0 {
        return None;
    }
    let slope = all.c[0];
    let bend = start.abs() / (1.0 + slope * slope).powf(1.5);
    let radius = (bend * len(far) > COLLINEAR).then_some(1.0 / bend);
    Some((all.along(), radius))
}

/// The [`poly_along`] the frame in which it leaves the origin flat, by the secant rule on the
/// angle of the frame from the chord to the last point. None when it does not converge.
fn flat_fit(ps: &[V], t: V) -> Option<Poly> {
    let e1 = unit(*ps.last()?);
    let e2 = unit(cross(t, e1));
    let along = |phi: f64| add(scale(e1, phi.cos()), scale(e2, phi.sin()));
    // The angle between the frame at `phi` and the curve's direction at the origin.
    let lean = |phi: f64| poly_along(ps, t, along(phi)).map(|f| f.c[0].atan());
    let (mut p0, mut f0) = (0.0, lean(0.0)?);
    let (mut p1, mut f1) = (f0, lean(f0)?);
    for _ in 0..FITS {
        if f1.abs() <= TURN {
            break;
        }
        if (f1 - f0).abs() <= f64::EPSILON {
            return None;
        }
        let p2 = p1 - f1 * (p1 - p0) / (f1 - f0);
        (p0, f0) = (p1, f1);
        (p1, f1) = (p2, lean(p2)?);
    }
    if f1.abs() > TURN || p1.abs() >= std::f64::consts::FRAC_PI_2 {
        return None;
    }
    poly_along(ps, t, along(p1))
}

/// A polynomial h(s) = c1 s + c2 s^2 + ... in the frame `e1` (s), `e2` (h).
struct Poly {
    e1: V,
    e2: V,
    /// c1, c2, ...: c_k in mm^(1 - k).
    c: Vec<f64>,
    /// The largest s of the points, in mm.
    reach: f64,
}

impl Poly {
    /// The direction of the curve at the origin.
    fn along(&self) -> V {
        add(
            self.e1,
            scale(self.e2, self.c.first().copied().unwrap_or(0.0)),
        )
    }
}

/// The polynomial h(s) = c1 s + ... + cn s^n through the origin and the n points `ps` of the
/// plane square to `t`, s along `d` and h square to it in the plane. Exact for a polynomial of
/// degree n in that frame, and close for any smooth bend that the points follow. None for fewer
/// than three or more than [`MOST`] points, or when two points share an s.
fn poly_along(ps: &[V], t: V, d: V) -> Option<Poly> {
    let n = ps.len();
    if !(3..=MOST).contains(&n) {
        return None;
    }
    // In units of the chord, so that the terms are of one size.
    let l = len(*ps.last()?);
    let e1 = unit(d);
    let e2 = unit(cross(t, e1));
    let mut m: Vec<Vec<f64>> = ps
        .iter()
        .map(|p| {
            let s = dot(*p, e1) / l;
            let mut row: Vec<f64> = (1..=n).map(|k| s.powi(k as i32)).collect();
            row.push(dot(*p, e2) / l);
            row
        })
        .collect();
    let reach = m.iter().map(|r| r[0]).fold(0.0, f64::max) * l;
    // Gaussian elimination with the largest pivot of each column.
    for k in 0..n {
        let p = (k..n).max_by(|a, b| m[*a][k].abs().total_cmp(&m[*b][k].abs()))?;
        if m[p][k].abs() <= COLLINEAR {
            return None;
        }
        m.swap(k, p);
        let pivot = m[k].clone();
        for row in m.iter_mut().skip(k + 1) {
            let f = row[k] / pivot[k];
            for (x, y) in row.iter_mut().zip(&pivot).skip(k) {
                *x -= f * y;
            }
        }
    }
    let mut c = vec![0.0; n];
    for k in (0..n).rev() {
        let rest: f64 = (k + 1..n).map(|j| m[k][j] * c[j]).sum();
        c[k] = (m[k][n] - rest) / m[k][k];
    }
    // Back from units of the chord: c_k per mm^(k - 1).
    for (k, ck) in c.iter_mut().enumerate() {
        *ck /= l.powi(k as i32);
    }
    Some(Poly { e1, e2, c, reach })
}
