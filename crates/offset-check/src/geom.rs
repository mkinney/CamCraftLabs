//! Planar loops with lines and arcs, sampled on the true arc. Source: our own
//! design (CamCraftLabs#24); the arc sampling follows the cl-check pilot's
//! lesson that chords of a coarse arc give false errors.

use std::f64::consts::TAU;

use serde::Deserialize;

pub type P2 = [f64; 2];
/// A closed polyline: the last point joins the first.
pub type Loop = Vec<P2>;

/// One segment of a loop in a case file: a line to `to`, or, with `center`
/// and `ccw`, an arc to `to` around `center` (a full circle when `to` is the
/// start point).
#[derive(Debug, Clone, Deserialize)]
pub struct Seg {
    pub to: P2,
    pub center: Option<P2>,
    pub ccw: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoopSpec {
    pub start: P2,
    pub segs: Vec<Seg>,
}

/// Points on the arc from `from` to `to` about `center`, `from` included and
/// `to` excluded. The chord sag between neighbours is at most `sag`.
pub fn arc_points(from: P2, to: P2, center: P2, ccw: bool, sag: f64) -> Result<Loop, String> {
    let r = (from[0] - center[0]).hypot(from[1] - center[1]);
    let r_end = (to[0] - center[0]).hypot(to[1] - center[1]);
    if !(r.is_finite() && r > 0.0) {
        return Err("arc with zero radius".into());
    }
    // CamCraft writes coordinates with six decimals: the two ends of an arc
    // may differ by about 1e-6 mm from rounding alone.
    if (r - r_end).abs() > 5e-6 * r.max(1.0) {
        return Err(format!("arc ends are {r} and {r_end} from the centre"));
    }
    let a0 = (from[1] - center[1]).atan2(from[0] - center[0]);
    let a1 = (to[1] - center[1]).atan2(to[0] - center[0]);
    let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
    while sweep <= 1e-12 {
        sweep += TAU;
    }
    while sweep > TAU + 1e-9 {
        sweep -= TAU;
    }
    let step = 2.0 * (1.0 - (sag / r).min(1.0)).acos();
    let n = if step > 0.0 {
        (sweep / step).ceil().max(1.0) as usize
    } else {
        1
    };
    let dir = if ccw { 1.0 } else { -1.0 };
    Ok((0..n)
        .map(|k| {
            let a = a0 + dir * sweep * k as f64 / n as f64;
            [center[0] + r * a.cos(), center[1] + r * a.sin()]
        })
        .collect())
}

impl LoopSpec {
    /// The loop as a closed polyline, arcs sampled on the true arc.
    pub fn sample(&self, sag: f64) -> Result<Loop, String> {
        let mut out = Loop::new();
        let mut at = self.start;
        for s in &self.segs {
            match (s.center, s.ccw) {
                (Some(c), Some(ccw)) => out.extend(arc_points(at, s.to, c, ccw, sag)?),
                (None, None) => out.push(at),
                _ => return Err("a segment needs both `center` and `ccw`, or neither".into()),
            }
            at = s.to;
        }
        if at != self.start {
            out.push(at);
        }
        dedup(&mut out);
        if out.len() < 3 {
            return Err("a loop needs at least three points".into());
        }
        Ok(out)
    }
}

fn dedup(l: &mut Loop) {
    l.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9);
    while l.len() > 1 && {
        let (f, e) = (l[0], l[l.len() - 1]);
        (f[0] - e[0]).hypot(f[1] - e[1]) < 1e-9
    } {
        l.pop();
    }
}

/// Signed area: positive for counterclockwise.
pub fn area(l: &[P2]) -> f64 {
    let n = l.len();
    (0..n)
        .map(|i| {
            let (a, b) = (l[i], l[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

pub fn reversed(l: &[P2]) -> Loop {
    l.iter().rev().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_circle_samples_lie_on_the_circle() {
        let pts = arc_points([5.0, 0.0], [5.0, 0.0], [0.0, 0.0], true, 0.001).unwrap();
        assert!(pts.len() > 20);
        for p in &pts {
            assert!((p[0].hypot(p[1]) - 5.0).abs() < 1e-9);
        }
        assert!(area(&pts) > 0.0);
    }

    #[test]
    fn clockwise_arc_runs_clockwise() {
        let pts = arc_points([5.0, 0.0], [-5.0, 0.0], [0.0, 0.0], false, 0.01).unwrap();
        assert!(pts.iter().skip(1).all(|p| p[1] < 1e-9));
    }

    #[test]
    fn bad_arc_is_an_error() {
        assert!(arc_points([5.0, 0.0], [4.0, 0.0], [0.0, 0.0], true, 0.01).is_err());
    }
}
