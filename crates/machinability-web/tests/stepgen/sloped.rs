//! A block with a sloped top and an upright round hole through it, as STEP text (CamCraftLabs#1617).
//! The rim on the slope is a B-spline, and the reader splits an edge evenly by its parameter, so the
//! parameter of the spline decides how coarse the mesh of the rim is.
//! Our own code; the entities are those of ISO 10303-42.

use super::{P, Step, X, Y, Z};
use std::f64::consts::TAU;

/// The parameter of the rim on the slope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Along {
    /// The length of the rim: few steps where a steep rim turns sharply.
    Length,
    /// The angle round the hole: the same steps all round it.
    Angle,
}

/// Spans of the spline: it is within 1e-5 mm of the true rim up to a slope of 80 degrees.
const SPANS: usize = 256;

impl Step {
    /// A closed cubic spline of Bezier spans with equal steps of its parameter, from the points and
    /// their derivatives by the number of the span.
    pub(super) fn smooth_ring(&mut self, start: (usize, P), points: &[(P, P)]) -> usize {
        let n = points.len();
        let mut poles = vec![points[0].0];
        for i in 0..n {
            let ((p, dp), (q, dq)) = (points[i], points[(i + 1) % n]);
            poles.push([0, 1, 2].map(|k| p[k] + dp[k] / 3.0));
            poles.push([0, 1, 2].map(|k| q[k] - dq[k] / 3.0));
            poles.push(q);
        }
        let ids: Vec<String> = poles.iter().map(|p| format!("#{}", self.pt(*p))).collect();
        let often = |i: usize| if i == 0 || i == n { "4" } else { "3" };
        let times: Vec<&str> = (0..=n).map(often).collect();
        let knots: Vec<String> = (0..=n).map(|i| format!("{i}.0")).collect();
        let c = self.add(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.T.,.F.,({}),({}),.UNSPECIFIED.)",
            ids.join(","),
            times.join(","),
            knots.join(",")
        ));
        self.add(format!("EDGE_CURVE('',#{0},#{0},#{c},.T.)", start.0))
    }
}

/// The angles round the hole at equal steps of `along`, for a rim whose length grows by `speed` for
/// each radian, each with its derivative by the number of the step.
pub(super) fn angles(speed: impl Fn(f64) -> f64, along: Along) -> Vec<(f64, f64)> {
    let step = TAU / SPANS as f64;
    if along == Along::Angle {
        return (0..SPANS).map(|i| (i as f64 * step, step)).collect();
    }
    // The length up to each of many small steps.
    let fine = 20_000;
    let h = TAU / f64::from(fine);
    let mut sums = vec![0.0];
    for i in 0..fine {
        let t = f64::from(i) * h;
        let piece = h / 6.0 * (speed(t) + 4.0 * speed(t + h / 2.0) + speed(t + h));
        sums.push(sums[sums.len() - 1] + piece);
    }
    let one = sums[sums.len() - 1] / SPANS as f64;
    let at = |i: usize| {
        let want = one * i as f64;
        let k = sums.partition_point(|s| *s <= want).max(1) - 1;
        let t = (k as f64 + (want - sums[k]) / (sums[k + 1] - sums[k])) * h;
        (t, one / speed(t))
    };
    (0..SPANS).map(at).collect()
}

/// A block 30 x 30 whose top rises along x at `slope` degrees from 10 mm at x = 0, with a through
/// hole of radius `r` along z in its middle, and the box `bar` that touches nothing.
pub fn sloped(r: f64, slope: f64, along: Along, bar: Option<super::plate::Bar>) -> String {
    let steep = slope.to_radians().tan();
    let top = |x: f64| 10.0 + steep * x;
    let mut s = Step::new();
    let xy = [[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [0.0, 30.0]];
    let low = xy.map(|q| s.vertex([q[0], q[1], 0.0]));
    let high = xy.map(|q| s.vertex([q[0], q[1], top(q[0])]));
    let next = |i: usize| (i + 1) % 4;
    let around_low = [0, 1, 2, 3].map(|i| s.line(low[i], low[next(i)]));
    let around_high = [0, 1, 2, 3].map(|i| s.line(high[i], high[next(i)]));
    let up = [0, 1, 2, 3].map(|i| s.line(low[i], high[i]));
    let speed = |t: f64| r * (1.0 + (steep * t.sin()).powi(2)).sqrt();
    let rim: Vec<(P, P)> = angles(speed, along)
        .into_iter()
        .map(|(t, dt)| {
            let (x, dx) = (15.0 + r * t.cos(), -r * t.sin() * dt);
            let y = (15.0 + r * t.sin(), r * t.cos() * dt);
            ([x, y.0, top(x)], [dx, y.1, steep * dx])
        })
        .collect();
    let (a, b) = (s.vertex([15.0 + r, 15.0, 0.0]), s.vertex(rim[0].0));
    let ring_low = s.arc(a, a, [15.0, 15.0, 0.0], Z, X, r);
    let ring_high = s.smooth_ring(b, &rim);
    let seam = s.line(a, b);
    let wall = s.cylinder([15.0, 15.0, 0.0], Z, X, r);
    let round = [
        (seam, true),
        (ring_high, true),
        (seam, false),
        (ring_low, false),
    ];
    let mut faces = vec![s.face(wall, false, &round)];
    let (sin, cos) = slope.to_radians().sin_cos();
    let over = s.plane(high[0].1, [-sin, 0.0, cos], Y);
    let outer = around_high.map(|e| (e, true));
    faces.push(s.face_with_holes(over, true, &[&outer, &[(ring_high, false)]]));
    let under = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let outer: Vec<(usize, bool)> = around_low.iter().rev().map(|e| (*e, false)).collect();
    faces.push(s.face_with_holes(under, true, &[&outer, &[(ring_low, true)]]));
    let normals = [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]];
    for i in 0..4 {
        let side = s.plane(low[i].1, normals[i], Z);
        let round = [
            (around_low[i], true),
            (up[next(i)], true),
            (around_high[i], false),
            (up[i], false),
        ];
        faces.push(s.face(side, true, &round));
    }
    if let Some(bar) = bar {
        faces.extend(super::plate::faces(&mut s, bar, &[]));
    }
    s.text(&faces)
}
