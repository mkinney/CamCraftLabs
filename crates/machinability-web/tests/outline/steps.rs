//! Corners of an outline that are drawn in small flats (review of CamCraftLabs#1635), and what a
//! round tool leaves at a point of an outline, measured with no formula of the rule: the middle of
//! the tool is moved away from the point in every direction until the whole tool is clear of all
//! the walls, and the nearest such place counts.
//! Provenance: our own plane geometry.

use super::{Pt, Q, line};

fn sub(a: Q, b: Q) -> Q {
    [a[0] - b[0], a[1] - b[1]]
}

fn length(a: Q) -> f64 {
    a[0].hypot(a[1])
}

/// The flats of one corner: `turns` degrees at each bend (one more than there are flats), and the
/// length of each flat.
#[derive(Clone, Debug)]
pub struct Flats {
    pub turns: Vec<f64>,
    pub lengths: Vec<f64>,
}

/// `n` flats that touch a round of radius `r`, with equal bends that make `turn` degrees.
pub fn on_round(turn: f64, n: usize, r: f64) -> Flats {
    let one = turn / (n + 1) as f64;
    Flats {
        turns: vec![one; n + 1],
        lengths: vec![2.0 * r * (one / 2.0).to_radians().tan(); n],
    }
}

/// Chords of a round of radius `r` that runs on smoothly into both walls; `shares` are the parts of
/// the turn that they span.
pub fn chords(turn: f64, shares: &[f64], r: f64) -> Flats {
    let sum: f64 = shares.iter().sum();
    let span: Vec<f64> = shares.iter().map(|s| turn * s / sum).collect();
    let mut turns = vec![span[0] / 2.0];
    turns.extend(span.windows(2).map(|w| (w[0] + w[1]) / 2.0));
    turns.push(span[span.len() - 1] / 2.0);
    let chord = |s: &f64| 2.0 * r * (s / 2.0).to_radians().sin();
    Flats {
        turns,
        lengths: span.iter().map(chord).collect(),
    }
}

/// The clockwise opening `corners` with each corner drawn in the flats that `of` gives for its
/// number and its turn in degrees.
pub fn stepped(corners: &[Q], of: &dyn Fn(usize, f64) -> Flats) -> Vec<Pt> {
    let n = corners.len();
    let unit = |a: Q| [a[0] / length(a), a[1] / length(a)];
    let mut out = Vec::new();
    for (k, c) in corners.iter().enumerate() {
        let d = unit(sub(*c, corners[(k + n - 1) % n]));
        let e = unit(sub(corners[(k + 1) % n], *c));
        let (sin, cos) = (d[0] * e[1] - d[1] * e[0], d[0] * e[0] + d[1] * e[1]);
        let flats = of(k, (-sin).atan2(cos).to_degrees());
        let (mut way, mut sum, mut points) = (0.0_f64, [0.0; 2], vec![[0.0; 2]]);
        for (t, l) in flats.turns.iter().zip(&flats.lengths) {
            way -= t.to_radians();
            let (s, c) = way.sin_cos();
            sum = [
                sum[0] + l * (c * d[0] - s * d[1]),
                sum[1] + l * (s * d[0] + c * d[1]),
            ];
            points.push(sum);
        }
        // The flats end on the second wall: they start this far back along the first one.
        let back = (sum[0] * e[1] - sum[1] * e[0]) / sin;
        let from = [c[0] - back * d[0], c[1] - back * d[1]];
        out.extend(points.iter().map(|p| line(from[0] + p[0], from[1] + p[1])));
    }
    out
}

/// The corner at `c` between the points `a` and `b` of its walls in `n` flats along a smooth curve
/// from one to the other, in even steps of its parameter, else in ever longer ones.
pub fn curve(a: Q, c: Q, b: Q, n: usize, even: bool) -> Vec<Q> {
    let at = |i: usize| {
        let x = i as f64 / n as f64;
        let t = if even { x } else { x * (0.4 + 0.6 * x) };
        let part =
            |k: usize| (1.0 - t).powi(2) * a[k] + 2.0 * t * (1.0 - t) * c[k] + t.powi(2) * b[k];
        [part(0), part(1)]
    };
    (0..=n).map(at).collect()
}

/// The distance from `p` to the side of the outline from `a` to `b`.
fn off(p: Q, a: &Pt, b: Q) -> f64 {
    let ends = length(sub(p, a.p)).min(length(sub(p, b)));
    let Some((o, left)) = a.arc else {
        let d = sub(b, a.p);
        let t = ((p[0] - a.p[0]) * d[0] + (p[1] - a.p[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]);
        let t = t.clamp(0.0, 1.0);
        return length(sub(p, [a.p[0] + t * d[0], a.p[1] + t * d[1]]));
    };
    let angle = |q: Q| (q[1] - o[1]).atan2(q[0] - o[0]);
    let from = |q: Q| {
        let x = angle(q) - angle(a.p);
        (if left { x } else { -x }).rem_euclid(std::f64::consts::TAU)
    };
    if from(p) <= from(b) {
        (length(sub(p, o)) - length(sub(a.p, o))).abs()
    } else {
        ends
    }
}

/// The outline as points, with its arcs in pieces of at most 3 degrees.
fn points(all: &[Pt]) -> Vec<Q> {
    let mut out = Vec::new();
    for (i, a) in all.iter().enumerate() {
        out.push(a.p);
        let Some((o, left)) = a.arc else {
            continue;
        };
        let b = all[(i + 1) % all.len()].p;
        let from = (a.p[1] - o[1]).atan2(a.p[0] - o[0]);
        let to = (b[1] - o[1]).atan2(b[0] - o[0]);
        let way = if left { 1.0 } else { -1.0 };
        let sweep = (way * (to - from)).rem_euclid(std::f64::consts::TAU);
        let r = length(sub(a.p, o));
        for k in 1..120 {
            let angle = from + way * sweep * f64::from(k) / 120.0;
            out.push([o[0] + r * angle.cos(), o[1] + r * angle.sin()]);
        }
    }
    out
}

/// True when `p` lies in the outline.
fn inside(outline: &[Q], p: Q) -> bool {
    let n = outline.len();
    let crossed = |i: &usize| {
        let (a, b) = (outline[*i], outline[(i + 1) % n]);
        (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    };
    (0..n).filter(crossed).count() % 2 == 1
}

/// The turn of the outline at its corner `k`, in degrees, with the direction of an arc at its end.
pub fn turn_at(all: &[Pt], k: usize) -> f64 {
    let n = all.len();
    let way = |i: usize, at: Q| match all[i].arc {
        None => sub(all[(i + 1) % n].p, all[i].p),
        Some((o, left)) => {
            let out = sub(at, o);
            if left {
                [-out[1], out[0]]
            } else {
                [out[1], -out[0]]
            }
        }
    };
    let (d, e) = (way((k + n - 1) % n, all[k].p), way(k, all[k].p));
    let sin = d[0] * e[1] - d[1] * e[0];
    sin.atan2(d[0] * e[0] + d[1] * e[1]).to_degrees().abs()
}

/// How much a tool of radius `r` leaves at the corner `k` of the opening `all`, in mm; `far` when
/// there is no place for it within that distance.
pub fn left_at(all: &[Pt], k: usize, r: f64, far: f64) -> f64 {
    let n = all.len();
    let v = all[k].p;
    let outline = points(all);
    let clear = |p: Q| {
        let to = |i: usize| off(p, &all[i], all[(i + 1) % n].p);
        (0..n).map(to).fold(f64::MAX, f64::min)
    };
    // The first free place along one direction. The room round the middle grows by at most the way
    // that it is moved, so no free place is stepped over.
    let along = |angle: f64, most: f64| {
        let (s, c) = angle.sin_cos();
        let mut t = r;
        while t < most {
            let p = [v[0] + t * c, v[1] + t * s];
            let lack = r - clear(p);
            if lack <= 1e-6 {
                return if inside(&outline, p) { t } else { f64::MAX };
            }
            t += lack.max(1e-5);
        }
        f64::MAX
    };
    let (mut best, mut at) = (r + far, 0.0);
    let mut step = std::f64::consts::TAU / 720.0;
    // A rough look first: a near place found early makes the rest of the look short.
    for i in 0..24 {
        let angle = f64::from(i * 30) * step;
        let t = along(angle, best);
        if t < best {
            (best, at) = (t, angle);
        }
    }
    for i in 0..720 {
        let angle = f64::from(i) * step;
        let t = along(angle, best);
        if t < best {
            (best, at) = (t, angle);
        }
    }
    while step > 1e-7 {
        step /= 4.0;
        for i in -4..=4 {
            let angle = at + f64::from(i) * step;
            let t = along(angle, best);
            if t < best {
                (best, at) = (t, angle);
            }
        }
    }
    best - r
}
