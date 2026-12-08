//! Interpolation between two waypoints. A control with tool centre point
//! control moves the tip in a straight line while each rotary axis turns
//! linearly in its own angle, so the tool axis between two poses is the axis
//! of the interpolated angles (not a great-circle slerp). The step count
//! bounds the chord error of the tool: a tool of reach L that turns by an
//! angle step t moves its far end off the true path by about L t^2 / 8, so
//! t is at most sqrt(8 tol / L); the tip step is at most `max_step`. Source:
//! our own design; the chord-error bound is the standard sagitta formula.

use super::kin::{Kinematics, Pose};
use super::program::{State, Waypoint};

/// Sampling limits of an operation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Allowed chord error of the far end of the tool assembly, mm.
    pub tolerance: f64,
    /// Longest step of the tool tip, mm.
    pub max_step: f64,
    /// Reach of the tool assembly from the tip, mm.
    pub reach: f64,
}

/// One sampled pose of a move.
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub line: usize,
    pub rapid: bool,
    pub pose: Pose,
}

/// Number of steps from `from` to `to` (at least 1).
pub fn steps(from: &State, to: &State, lim: &Limits) -> usize {
    let d = (0..3)
        .map(|k| (to.xyz[k] - from.xyz[k]).powi(2))
        .sum::<f64>()
        .sqrt();
    let turn = from
        .angles
        .iter()
        .zip(&to.angles)
        .map(|(a, b)| (b - a).abs())
        .fold(0.0, f64::max);
    let max_deg = (8.0 * lim.tolerance / lim.reach.max(1e-6))
        .sqrt()
        .to_degrees();
    let by_tip = (d / lim.max_step).ceil();
    let by_turn = (turn / max_deg).ceil();
    by_tip.max(by_turn).max(1.0) as usize
}

/// The samples of one waypoint: the end pose, and the poses between the
/// start and the end when the start is known.
pub fn samples(w: &Waypoint, kin: &Kinematics, lim: &Limits) -> Vec<Sample> {
    let mut out = Vec::new();
    let at = |t: f64, a: &State, b: &State| {
        let xyz = [0, 1, 2].map(|k| a.xyz[k] + (b.xyz[k] - a.xyz[k]) * t);
        let ang: Vec<f64> = a
            .angles
            .iter()
            .zip(&b.angles)
            .map(|(p, q)| p + (q - p) * t)
            .collect();
        kin.pose(xyz, &ang)
    };
    match &w.from {
        Some(from) => {
            let n = steps(from, &w.to, lim);
            for i in 1..=n {
                out.push(Sample {
                    line: w.line,
                    rapid: w.rapid,
                    pose: at(i as f64 / n as f64, from, &w.to),
                });
            }
        }
        None => out.push(Sample {
            line: w.line,
            rapid: w.rapid,
            pose: kin.pose(w.to.xyz, &w.to.angles),
        }),
    }
    out
}

#[cfg(test)]
#[path = "interp_tests.rs"]
mod tests;
