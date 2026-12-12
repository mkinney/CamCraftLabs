//! Speed along the path: each move runs a trapezoid speed profile (accelerate, cruise,
//! slow down) limited by the path acceleration, and each corner between two moves has
//! a highest speed set by the path mode. Provenance: our own code from the equations
//! of constant acceleration (v² = v0² + 2·a·s) and of motion on a circle (a = v²/r);
//! no control's planner code is used.

use std::f64::consts::PI;

use crate::issue::{Move, MoveKind};
use crate::machine::Machine;

/// One move as the planner sees it, in machine units and seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seg {
    pub len: f64,
    /// Highest speed along the move (units per second).
    pub vmax: f64,
    /// Acceleration along the path (units per second squared).
    pub accel: f64,
}

/// Time to run `len` from speed `v0` to speed `v1`, at most `vmax`, with acceleration `a`.
/// The planner only gives speeds that the move can reach.
pub fn seg_time(len: f64, v0: f64, v1: f64, vmax: f64, a: f64) -> f64 {
    if len <= 0.0 {
        return 0.0;
    }
    let peak = ((2.0 * a * len + v0 * v0 + v1 * v1) / 2.0).max(0.0).sqrt();
    if peak <= vmax {
        // No cruise: speed up to the peak, then slow down (or one ramp only).
        (2.0 * peak - v0 - v1) / a
    } else {
        let up = (vmax * vmax - v0 * v0) / (2.0 * a);
        let down = (vmax * vmax - v1 * v1) / (2.0 * a);
        (vmax - v0) / a + (vmax - v1) / a + (len - up - down) / vmax
    }
}

/// Times of the moves `segs`. `limit[j]` is the highest speed at junction `j` (the start
/// of `segs[j]`); `limit[0]` and `limit[segs.len()]` are the start and the end (zero).
pub fn plan(segs: &[Seg], limit: &[f64]) -> Vec<f64> {
    let n = segs.len();
    let mut v: Vec<f64> = (0..=n)
        .map(|j| {
            let mut s = limit.get(j).copied().unwrap_or(0.0);
            if j > 0 {
                s = s.min(segs[j - 1].vmax);
            }
            if j < n {
                s = s.min(segs[j].vmax);
            }
            s
        })
        .collect();
    // Backward: slow down in time for every later limit. Forward: speed up only as far
    // as the move allows.
    for i in (0..n).rev() {
        let reach = (v[i + 1] * v[i + 1] + 2.0 * segs[i].accel * segs[i].len).sqrt();
        v[i] = v[i].min(reach);
    }
    for i in 0..n {
        let reach = (v[i] * v[i] + 2.0 * segs[i].accel * segs[i].len).sqrt();
        v[i + 1] = v[i + 1].min(reach);
    }
    segs.iter()
        .enumerate()
        .map(|(i, s)| seg_time(s.len, v[i], v[i + 1], s.vmax, s.accel))
        .collect()
}

/// Angle between two unit directions, 0 for straight on and π for a reversal. It is
/// atan2(|a × b|, a · b), not acos(a · b): near 1 the acos of a dot product rounded by one
/// ulp is already about 1.5e-8 rad, so collinear moves off an axis would read as a corner.
/// The cross product of two collinear directions is zero up to rounding (about 1e-16).
pub fn turn_angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let sin = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    sin.atan2(dot)
}

/// Below this turn (radians) two moves count as one straight line: far above the rounding
/// of [`turn_angle`] (about 1e-16 rad), far below any turn a program writes on purpose.
pub const STRAIGHT: f64 = 1e-9;

/// Highest speed through a corner that may be rounded by at most `tol`: a circular
/// blend tangent to both moves, whose middle is `tol` from the corner, has the radius
/// r = tol·sin(h)/(1 − sin(h)) with h half the inside angle; it must also fit in `room`
/// (half the shorter move), so r ≤ room·tan(h). The speed on it is √(accel·r).
pub fn blend_speed(turn: f64, tol: f64, accel: f64, room: f64) -> f64 {
    if turn < STRAIGHT {
        return f64::INFINITY;
    }
    if turn > PI - STRAIGHT {
        return 0.0;
    }
    let h = (PI - turn) / 2.0;
    let r = (tol * h.sin() / (1.0 - h.sin())).min(room * h.tan());
    (accel * r).max(0.0).sqrt()
}

/// Geometry of one move in machine units: length, start and end direction, and for an
/// arc its radius and the axes in its plane.
#[derive(Debug, Clone, PartialEq)]
pub struct Geo {
    pub len: f64,
    pub dir_in: [f64; 3],
    pub dir_out: [f64; 3],
    /// Share of the motion on each axis (|direction| of a line; 1 on the axes of an arc).
    pub share: [f64; 3],
    pub radius: Option<f64>,
    pub plane_axes: (usize, usize),
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n == 0.0 {
        [0.0; 3]
    } else {
        [v[0] / n, v[1] / n, v[2] / n]
    }
}

/// A straight move from `s` to `e`.
pub fn line(s: [f64; 3], e: [f64; 3]) -> Geo {
    let d = [e[0] - s[0], e[1] - s[1], e[2] - s[2]];
    let u = unit(d);
    Geo {
        len: (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(),
        dir_in: u,
        dir_out: u,
        share: [u[0].abs(), u[1].abs(), u[2].abs()],
        radius: None,
        plane_axes: (0, 1),
    }
}

/// An arc (or helix) from `s` to `e` around `c`, in the plane of axes `a1`, `a2` with
/// normal axis `an`. A start equal to the end is a full circle, as in RS274NGC.
pub fn arc(s: [f64; 3], e: [f64; 3], c: [f64; 3], ccw: bool, axes: [usize; 3]) -> Option<Geo> {
    let [a1, a2, an] = axes;
    let (rs1, rs2) = (s[a1] - c[a1], s[a2] - c[a2]);
    let (re1, re2) = (e[a1] - c[a1], e[a2] - c[a2]);
    let r = rs1.hypot(rs2);
    if r <= 0.0 {
        return None;
    }
    let (ang_s, ang_e) = (rs2.atan2(rs1), re2.atan2(re1));
    let tau = 2.0 * PI;
    let mut sweep = if ccw {
        (ang_e - ang_s).rem_euclid(tau)
    } else {
        (ang_s - ang_e).rem_euclid(tau)
    };
    if sweep < STRAIGHT {
        sweep = tau;
    }
    let h = e[an] - s[an];
    let len = (r * sweep).hypot(h);
    let tangent = |p1: f64, p2: f64| {
        let pr = p1.hypot(p2).max(f64::MIN_POSITIVE);
        let (t1, t2) = if ccw { (-p2, p1) } else { (p2, -p1) };
        let mut t = [0.0; 3];
        t[a1] = t1 / pr * r * sweep;
        t[a2] = t2 / pr * r * sweep;
        t[an] = h;
        unit(t)
    };
    let mut share = [0.0; 3];
    share[a1] = 1.0;
    share[a2] = 1.0;
    share[an] = if len > 0.0 { (h / len).abs() } else { 0.0 };
    Some(Geo {
        len,
        dir_in: tangent(rs1, rs2),
        dir_out: tangent(re1, re2),
        share,
        radius: Some(r),
        plane_axes: (a1, a2),
    })
}

const AXES3: [[usize; 3]; 3] = [[0, 1, 2], [2, 0, 1], [1, 2, 0]];

/// Geometry of a move in machine units, or why it cannot be timed.
pub(crate) fn of_move(m: &Move, machine: &Machine) -> Result<Geo, String> {
    if m.kind == MoveKind::Probe {
        return Err("G38 probing: the time until contact is not known".to_string());
    }
    if (3..6).any(|i| (m.end[i] - m.start[i]).abs() > 1e-12) {
        return Err("a move of a rotary axis (A, B or C): rotary rates are not modelled".into());
    }
    let k = machine.to_program(m.inch);
    let p = |v: [f64; 6]| [v[0] / k, v[1] / k, v[2] / k];
    let (s, e) = (p(m.start), p(m.end));
    match m.arc {
        None => Ok(line(s, e)),
        Some((c, ccw)) => {
            let axes = match m.plane {
                180 => AXES3[1],
                190 => AXES3[2],
                _ => AXES3[0],
            };
            arc(s, e, [c[0] / k, c[1] / k, c[2] / k], ccw, axes)
                .ok_or_else(|| format!("line {}: arc with zero radius", m.line))
        }
    }
}

#[cfg(test)]
#[path = "trajectory_tests.rs"]
mod tests;
