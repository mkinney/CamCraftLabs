//! The curve that a freeform face follows across its edge, from the edge point and three mesh
//! points in the plane across the edge: a cubic, fitted in the frame of the edge's direction on
//! the other face, or in the frame in which it leaves the edge flat (CamCraftLabs#1078).
//! Provenance: our own geometry (Cramer's rule, the secant rule) on the B-rep of machinability's
//! reader.

use crate::sharp::COLLINEAR;
use machinability::geom::{V, add, cross, dot, len, scale, unit};

/// At most this many secant steps to the frame in which the cubic leaves the edge flat.
const FITS: usize = 50;
/// The cubic leaves the edge flat when its angle to the frame is below this (radians).
const TURN: f64 = 1e-12;

/// The direction at the origin, and the radius there, of the curve through the origin and the
/// three points `ps` of the plane square to `t` ([`cubic_along`]). It is fitted along `frame`
/// when one is given: the edge's direction on the other face, so that a tangent end leaves it
/// flat and a crease leaves it at its angle. Without one, in the frame in which the curve leaves
/// the origin flat, found by the secant rule on its angle from the chord, to convergence; plain
/// refits along each new direction swing round it (CamCraftLabs#1078). None when no such frame
/// is found, or when the cubic changes its bend between the edge and the furthest point: a
/// fourth-order bend of the true face makes such a cubic of a tangent end, and its slope at the
/// edge says nothing.
pub(crate) fn cubic(ps: [V; 3], t: V, frame: Option<V>) -> Option<(V, Option<f64>)> {
    let fit = match frame {
        Some(d) => cubic_along(
            ps,
            t,
            if dot(d, ps[2]) < 0.0 {
                scale(d, -1.0)
            } else {
                d
            },
        )?,
        None => flat_fit(ps, t)?,
    };
    // h''(s) = 2b + 6cs at the edge and at the furthest point.
    let (start, end) = (fit.b, fit.b + 3.0 * fit.c * fit.reach);
    if start * end < 0.0 {
        return None;
    }
    let bend = 2.0 * fit.b.abs() / (1.0 + fit.slope * fit.slope).powf(1.5);
    let radius = (bend * len(ps[2]) > COLLINEAR).then(|| 1.0 / bend);
    Some((add(fit.e1, scale(fit.e2, fit.slope)), radius))
}

/// The [`cubic_along`] the frame in which it leaves the origin flat, by the secant rule on the
/// angle of the frame from the chord to the last point. None when it does not converge.
fn flat_fit(ps: [V; 3], t: V) -> Option<Cubic> {
    let e1 = unit(ps[2]);
    let e2 = unit(cross(t, e1));
    let along = |phi: f64| add(scale(e1, phi.cos()), scale(e2, phi.sin()));
    // The angle between the frame at `phi` and the curve's direction at the origin.
    let lean = |phi: f64| cubic_along(ps, t, along(phi)).map(|f| f.slope.atan());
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
    cubic_along(ps, t, along(p1))
}

/// A cubic h(s) = a s + b s^2 + c s^3 in the frame `e1` (s), `e2` (h).
struct Cubic {
    e1: V,
    e2: V,
    /// The slope a at the origin.
    slope: f64,
    /// b, per mm.
    b: f64,
    /// c, per mm squared.
    c: f64,
    /// The largest s of the points, in mm.
    reach: f64,
}

/// The curve h(s) = a s + b s^2 + c s^3 through the origin and the three points `ps` of the
/// plane square to `t`, s along `d` and h square to it in the plane. Exact for a cubic in that
/// frame, and close for any smooth bend that the four points follow. None when two points share
/// an s.
fn cubic_along(ps: [V; 3], t: V, d: V) -> Option<Cubic> {
    // In units of the chord, so that the sums below are of one size.
    let l = len(ps[2]);
    let e1 = unit(d);
    let e2 = unit(cross(t, e1));
    let row = |p: &V| {
        let s = dot(*p, e1) / l;
        [s, s * s, s * s * s, dot(*p, e2) / l]
    };
    let m = [row(&ps[0]), row(&ps[1]), row(&ps[2])];
    let det = |c: [usize; 3]| {
        let at = |r: usize, k: usize| m[r][c[k]];
        at(0, 0) * (at(1, 1) * at(2, 2) - at(1, 2) * at(2, 1))
            - at(0, 1) * (at(1, 0) * at(2, 2) - at(1, 2) * at(2, 0))
            + at(0, 2) * (at(1, 0) * at(2, 1) - at(1, 1) * at(2, 0))
    };
    let d = det([0, 1, 2]);
    if d.abs() <= COLLINEAR {
        return None;
    }
    // Cramer's rule: the slope a, and b and c in units of the chord.
    let reach = m.iter().map(|r| r[0]).fold(0.0, f64::max) * l;
    Some(Cubic {
        e1,
        e2,
        slope: det([3, 1, 2]) / d,
        b: det([0, 3, 2]) / d / l,
        c: det([0, 1, 3]) / d / (l * l),
        reach,
    })
}
