//! Sample points along a move for the collision check, in the machine file's units.
//! Provenance: our own sampling of lines and arcs (CamCraftLabs#121).

use std::f64::consts::PI;

use crate::geometry::{CollisionTool, EPSILON, Geometry};
use crate::motion::plane_axes;
use crate::setup::Placed;

/// More than this many sample points on one move is too coarse to claim a check.
const MAX_SAMPLES: f64 = 8192.0;

/// The sample step: at most half the smaller tool or holder diameter and half the
/// smallest box extent.
pub(crate) fn sample_step(tool: &CollisionTool, geometry: &Geometry) -> f64 {
    let mut step = tool.diameter / 2.0;
    if tool.holder_diameter > 0.0 {
        step = step.min(tool.holder_diameter / 2.0);
    }
    for (_, solid) in geometry.named() {
        step = step.min(solid.min_extent() / 2.0);
    }
    step.max(1e-6)
}

/// The tool tip positions along one placed move, or the reason it cannot be sampled.
pub(crate) fn samples(m: &Placed, step: f64) -> Result<Vec<[f64; 3]>, &'static str> {
    let (start, end) = (m.start, m.end);
    match m.arc {
        None => {
            let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            line_samples(start, end, len, step)
        }
        Some((centre, ccw)) => {
            let (a1, a2, an, _, _) = plane_axes(m.plane);
            let r = (start[a1] - centre[a1]).hypot(start[a2] - centre[a2]);
            if r <= EPSILON {
                return Err("an arc with zero radius");
            }
            let angle_start = (start[a2] - centre[a2]).atan2(start[a1] - centre[a1]);
            let angle_end = (end[a2] - centre[a2]).atan2(end[a1] - centre[a1]);
            let sweep = if ccw {
                (angle_end - angle_start).rem_euclid(2.0 * PI)
            } else {
                (angle_start - angle_end).rem_euclid(2.0 * PI)
            };
            let sweep = if sweep < 1e-9 { 2.0 * PI } else { sweep };
            let rise = (end[an] - start[an]).abs();
            let len = (r * sweep).hypot(rise);
            let mut out = Vec::new();
            let count = sample_count(len, step)?;
            for i in 0..=count {
                let t = i as f64 / count as f64;
                let angle = if ccw {
                    angle_start + sweep * t
                } else {
                    angle_start - sweep * t
                };
                let mut point = end;
                point[a1] = centre[a1] + r * angle.cos();
                point[a2] = centre[a2] + r * angle.sin();
                point[an] = start[an] + (end[an] - start[an]) * t;
                out.push(point);
            }
            Ok(out)
        }
    }
}

fn line_samples(
    start: [f64; 3],
    end: [f64; 3],
    len: f64,
    step: f64,
) -> Result<Vec<[f64; 3]>, &'static str> {
    let count = sample_count(len, step)?;
    Ok((0..=count)
        .map(|i| {
            let t = i as f64 / count as f64;
            [
                start[0] + (end[0] - start[0]) * t,
                start[1] + (end[1] - start[1]) * t,
                start[2] + (end[2] - start[2]) * t,
            ]
        })
        .collect())
}

fn sample_count(len: f64, step: f64) -> Result<usize, &'static str> {
    let needed = len / step;
    if !needed.is_finite() || needed > MAX_SAMPLES {
        return Err("a move is too long for the sampled collision check");
    }
    Ok(needed.ceil().max(1.0) as usize)
}
