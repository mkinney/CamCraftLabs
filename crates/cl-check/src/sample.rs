//! Samples feed moves and rapids at a fixed largest step along the path: lines by
//! linear interpolation, XY arcs by angle (points on the true arc, Z linear
//! in the angle for a helix), as in the usual chordal sampling of CL paths.

use crate::Move;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Index of the move in the move list.
    pub mv: usize,
    pub p: [f64; 3],
}

/// Points along every move, at most `step` apart: feed moves, and rapids
/// that start from a known position. A rapid is checked as the straight
/// line between its ends; a control set for non-linear (dog-leg) rapids
/// moves otherwise.
/// The start point of a move is skipped when the previous move ended there.
pub fn sample(moves: &[Move], step: f64) -> Vec<Sample> {
    let mut out = Vec::new();
    let mut last: Option<[f64; 3]> = None;
    for (mv, m) in moves.iter().enumerate() {
        if m.from.iter().chain(&m.to).any(|v| !v.is_finite()) {
            last = None;
            continue;
        }
        let pts = points(m, step);
        let skip_first = last.is_some_and(|l| dist(l, m.from) < 1e-9);
        for (k, p) in pts.into_iter().enumerate() {
            if k == 0 && skip_first {
                continue;
            }
            out.push(Sample { mv, p });
        }
        last = Some(m.to);
    }
    out
}

/// The points of one move, start and end included.
pub fn points(m: &Move, step: f64) -> Vec<[f64; 3]> {
    match m.arc {
        None => {
            let n = (dist(m.from, m.to) / step).ceil().max(1.0) as usize;
            (0..=n)
                .map(|i| lerp(m.from, m.to, i as f64 / n as f64))
                .collect()
        }
        Some(a) => {
            let (cx, cy) = (a.center[0], a.center[1]);
            let r = (m.from[0] - cx).hypot(m.from[1] - cy);
            let a0 = (m.from[1] - cy).atan2(m.from[0] - cx);
            let a1 = (m.to[1] - cy).atan2(m.to[0] - cx);
            let mut sweep = a1 - a0;
            let tau = std::f64::consts::TAU;
            if a.ccw {
                while sweep <= 1e-12 {
                    sweep += tau;
                }
            } else {
                while sweep >= -1e-12 {
                    sweep -= tau;
                }
            }
            // A full circle comes out as one turn; an end point that is not
            // on the circle (rounded NC values) is reached by the last point.
            let len = (r * sweep.abs()).hypot(m.to[2] - m.from[2]);
            let n = (len / step).ceil().max(1.0) as usize;
            let rt = (m.to[0] - cx).hypot(m.to[1] - cy);
            (0..=n)
                .map(|i| {
                    let t = i as f64 / n as f64;
                    let ang = a0 + sweep * t;
                    let rr = r + (rt - r) * t;
                    [
                        cx + rr * ang.cos(),
                        cy + rr * ang.sin(),
                        m.from[2] + (m.to[2] - m.from[2]) * t,
                    ]
                })
                .collect()
        }
    }
}

fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arc, MoveKind};

    fn mv(from: [f64; 3], to: [f64; 3], arc: Option<Arc>) -> Move {
        Move {
            line: 1,
            kind: MoveKind::Feed,
            from,
            to,
            arc,
            op: 0,
            axis: [0.0, 0.0, 1.0],
        }
    }

    #[test]
    fn line_steps_and_shared_ends() {
        let a = mv([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], None);
        let b = mv([1.0, 0.0, 0.0], [1.0, 1.0, 0.0], None);
        let s = sample(&[a, b], 0.3);
        // 1 mm at 0.3: 4 steps, 5 points; the second move skips its start.
        assert_eq!(s.len(), 5 + 4);
        assert!(s.windows(2).all(|w| dist(w[0].p, w[1].p) <= 0.3 + 1e-12));
    }

    #[test]
    fn arc_points_lie_on_the_circle_and_go_the_right_way() {
        let ccw = mv(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, -1.0],
            Some(Arc {
                center: [0.0, 0.0],
                ccw: true,
            }),
        );
        let p = points(&ccw, 0.1);
        assert!(p.iter().all(|q| (q[0].hypot(q[1]) - 1.0).abs() < 1e-12));
        assert!(p[1][1] > 0.0 && p[1][0] > 0.0);
        assert!((p.last().map(|q| q[2]).unwrap_or(0.0) + 1.0).abs() < 1e-12);
        let cw = mv(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            Some(Arc {
                center: [0.0, 0.0],
                ccw: false,
            }),
        );
        let p = points(&cw, 0.1);
        // Clockwise from +X to +Y goes three quarters round, through -Y.
        assert!(p.iter().any(|q| q[1] < -0.99));
    }

    #[test]
    fn full_circle_is_one_turn() {
        let full = mv(
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            Some(Arc {
                center: [0.0, 0.0],
                ccw: true,
            }),
        );
        let p = points(&full, 0.1);
        assert!(p.len() > 60);
        assert!(p.iter().any(|q| q[0] < -0.99));
    }

    #[test]
    fn rapids_are_sampled_only_from_a_known_position() {
        let mut r = mv([0.0, 0.0, 0.0], [5.0, 0.0, 0.0], None);
        r.kind = MoveKind::Rapid;
        assert_eq!(sample(std::slice::from_ref(&r), 0.5).len(), 11);
        r.from[2] = f64::NAN;
        assert!(sample(&[r], 0.5).is_empty());
    }
}
