//! The cutting shape of a turning insert, in the (r, z) half plane of the
//! part, as a signed distance. Source: elementary plane geometry (distance to
//! a disc, to a disc cut by a slab, and to a rectangle); the offsets from the
//! posted point to the shape are case data, read from the program and the
//! tool table of the case, not from any CAM output.

use serde::Deserialize;

/// A point or vector in the part half plane: `[r, z]` (radius, axial).
pub type P2 = [f64; 2];

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case", deny_unknown_fields)]
pub enum Insert {
    /// A round nose. The centre is `nose_radius * centre` from the posted
    /// point (the posted point is the imaginary tip of the insert, so each
    /// part of `centre` is -1, 0 or 1).
    Round { nose_radius: f64, centre: P2 },
    /// A form tool: a disc of `nose_radius`, cut to `width` along Z.
    Form {
        nose_radius: f64,
        width: f64,
        centre: P2,
    },
    /// A grooving or parting blade. The posted point is the corner of the
    /// tip: the body covers r >= posted r and Z from the posted Z over
    /// `width` in the direction `z_side` (1 or -1).
    Blade { width: f64, z_side: f64 },
}

impl Insert {
    /// Refuses sizes that are not finite and positive, and a centre offset
    /// that is not -1, 0 or 1.
    pub fn validate(&self) -> Result<(), String> {
        let pos = |n: &str, x: f64| {
            if x.is_finite() && x > 0.0 {
                Ok(())
            } else {
                Err(format!(
                    "tool {n} must be finite and greater than 0, not {x}"
                ))
            }
        };
        let unit = |c: P2| {
            if c.iter().all(|v| [-1.0, 0.0, 1.0].contains(v)) {
                Ok(())
            } else {
                Err(format!("tool centre must hold -1, 0 or 1, not {c:?}"))
            }
        };
        match *self {
            Insert::Round {
                nose_radius,
                centre,
            } => {
                pos("nose_radius", nose_radius)?;
                unit(centre)
            }
            Insert::Form {
                nose_radius,
                width,
                centre,
            } => {
                pos("nose_radius", nose_radius)?;
                pos("width", width)?;
                unit(centre)
            }
            Insert::Blade { width, z_side } => {
                pos("width", width)?;
                if z_side == 1.0 || z_side == -1.0 {
                    Ok(())
                } else {
                    Err(format!("tool z_side must be 1 or -1, not {z_side}"))
                }
            }
        }
    }

    /// Points on the outline of the shape, relative to the posted point
    /// (about `n` of them; a blade is cut off 30 mm behind its tip).
    pub fn outline(&self, n: usize) -> Vec<P2> {
        let n = n.max(8);
        let arc = |c: P2, rn: f64, hw: Option<f64>| {
            let mut v = Vec::new();
            for i in 0..n {
                let a = std::f64::consts::TAU * i as f64 / n as f64;
                let p = [c[0] + rn * a.cos(), c[1] + rn * a.sin()];
                if hw.is_none_or(|h| (p[1] - c[1]).abs() <= h) {
                    v.push(p);
                }
            }
            v
        };
        match *self {
            Insert::Round {
                nose_radius,
                centre,
            } => arc(
                [centre[0] * nose_radius, centre[1] * nose_radius],
                nose_radius,
                None,
            ),
            Insert::Form {
                nose_radius,
                width,
                centre,
            } => {
                let c = [centre[0] * nose_radius, centre[1] * nose_radius];
                let hw = width / 2.0;
                let mut v = arc(c, nose_radius, Some(hw));
                if hw < nose_radius {
                    let k = (nose_radius * nose_radius - hw * hw).sqrt();
                    for i in 0..=n / 4 {
                        let r = c[0] - k + 2.0 * k * i as f64 / (n / 4) as f64;
                        v.push([r, c[1] + hw]);
                        v.push([r, c[1] - hw]);
                    }
                }
                v
            }
            Insert::Blade { width, z_side } => {
                let mut v = Vec::new();
                for i in 0..=n / 4 {
                    let t = i as f64 / (n / 4) as f64;
                    v.push([0.0, z_side * width * t]);
                    v.push([30.0 * t, 0.0]);
                    v.push([30.0 * t, z_side * width]);
                }
                v
            }
        }
    }

    /// Distance from `q` (a point relative to the posted point) to the
    /// shape: positive outside, negative inside (minus the depth of `q` in
    /// the shape).
    pub fn sdf(&self, q: P2) -> f64 {
        match *self {
            Insert::Round {
                nose_radius,
                centre,
            } => {
                let v = [
                    q[0] - centre[0] * nose_radius,
                    q[1] - centre[1] * nose_radius,
                ];
                v[0].hypot(v[1]) - nose_radius
            }
            Insert::Form {
                nose_radius,
                width,
                centre,
            } => {
                let v = [
                    q[0] - centre[0] * nose_radius,
                    q[1] - centre[1] * nose_radius,
                ];
                form_sdf(v, nose_radius, width / 2.0)
            }
            Insert::Blade { width, z_side } => {
                let z = q[1] * z_side;
                let out = (-q[0]).max(0.0).hypot((-z).max(z - width).max(0.0));
                if out > 0.0 {
                    out
                } else {
                    -(q[0].min(z).min(width - z))
                }
            }
        }
    }
}

/// Signed distance to a disc of radius `rn` about the origin, cut to
/// |z| <= `hw`. A slab wider than the disc does not cut it.
fn form_sdf(v: P2, rn: f64, hw: f64) -> f64 {
    let d_disc = v[0].hypot(v[1]) - rn;
    if hw >= rn {
        return d_disc;
    }
    let d_slab = v[1].abs() - hw;
    if d_disc < 0.0 && d_slab < 0.0 {
        return d_disc.max(d_slab);
    }
    // Outside: the nearest point of the region is on the arc (when its z is
    // inside the slab) or on one of the two flat edges (corners included).
    let k = (rn * rn - hw * hw).sqrt();
    let mut best = f64::INFINITY;
    let len = v[0].hypot(v[1]);
    if len > 0.0 {
        let a = [v[0] / len * rn, v[1] / len * rn];
        if a[1].abs() <= hw {
            best = best.min((v[0] - a[0]).hypot(v[1] - a[1]));
        }
    }
    for s in [-1.0, 1.0] {
        let e = [v[0].clamp(-k, k), s * hw];
        best = best.min((v[0] - e[0]).hypot(v[1] - e[1]));
    }
    best
}

#[cfg(test)]
#[path = "tool_tests.rs"]
mod tests;
