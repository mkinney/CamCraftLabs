//! formulas: published machining formulas, written out independently of CamCraft, so that
//! property tests can check CamCraft's own functions against them.
//!
//! Provenance: each function cites its record in `data/formulas/formulas.jsonl` (public
//! references and pages: ball-end cusp geometry, peripheral milling engagement and mean chip
//! thickness, chord sagitta, spindle speed and table feed). Our own notation and code.

pub mod check;

use std::f64::consts::PI;
use std::fmt;

/// An input outside the formula's valid range.
#[derive(Debug, Clone, PartialEq)]
pub struct FormulaError(pub String);

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FormulaError {}

fn positive(name: &str, v: f64) -> Result<f64, FormulaError> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(FormulaError(format!(
            "{name} must be a finite number > 0, got {v}"
        )))
    }
}

fn within(name: &str, v: f64, lo: f64, hi: f64) -> Result<f64, FormulaError> {
    if v.is_finite() && v >= lo && v <= hi {
        Ok(v)
    } else {
        Err(FormulaError(format!(
            "{name} must be in [{lo}, {hi}], got {v}"
        )))
    }
}

/// `scallop-ball-flat`: cusp height `h = R - sqrt(R^2 - (s/2)^2)` for ball radius `r` and
/// stepover `s`, valid for `0 <= s <= 2R`.
pub fn scallop_height(r: f64, s: f64) -> Result<f64, FormulaError> {
    let r = positive("ball radius", r)?;
    let s = within("stepover", s, 0.0, 2.0 * r)?;
    let half = s / 2.0;
    // (r - half)(r + half) keeps precision near s = 2R.
    Ok(r - ((r - half) * (r + half)).max(0.0).sqrt())
}

/// `scallop-ball-flat`, inverse: the stepover `s = 2*sqrt(2Rh - h^2)` that leaves cusp `h`,
/// valid for `0 <= h <= R`.
pub fn scallop_stepover(r: f64, h: f64) -> Result<f64, FormulaError> {
    let r = positive("ball radius", r)?;
    let h = within("cusp height", h, 0.0, r)?;
    Ok(2.0 * (h * (2.0 * r - h)).sqrt())
}

/// `engagement-angle`: `phi = acos(1 - 2 ae/D)` in radians, valid for `0 <= ae <= D`.
pub fn engagement_angle(ae: f64, d: f64) -> Result<f64, FormulaError> {
    let d = positive("cutter diameter", d)?;
    let ae = within("radial width of cut", ae, 0.0, d)?;
    Ok((1.0 - 2.0 * ae / d).clamp(-1.0, 1.0).acos())
}

/// `engagement-angle`, inverse: `ae = D (1 - cos phi) / 2`, valid for `0 <= phi <= pi`.
pub fn width_for_angle(phi: f64, d: f64) -> Result<f64, FormulaError> {
    let d = positive("cutter diameter", d)?;
    let phi = within("engagement angle", phi, 0.0, PI)?;
    Ok(d * (1.0 - phi.cos()) / 2.0)
}

/// `mean-chip-thickness`: `hm = fz (1 - cos phi) / phi`, valid for `0 < phi <= pi`.
pub fn mean_chip_thickness(fz: f64, phi: f64) -> Result<f64, FormulaError> {
    let fz = positive("feed per tooth", fz)?;
    let phi = within("engagement angle", phi, 0.0, PI)?;
    if phi == 0.0 {
        return Err(FormulaError("engagement angle must be > 0".into()));
    }
    Ok(fz * (1.0 - phi.cos()) / phi)
}

/// `chord-sagitta`: `e = r (1 - cos(theta/2))`, valid for `0 <= theta <= 2 pi`.
pub fn chord_sagitta(r: f64, theta: f64) -> Result<f64, FormulaError> {
    let r = positive("arc radius", r)?;
    let theta = within("chord angle", theta, 0.0, 2.0 * PI)?;
    // 1 - cos(x) = 2 sin^2(x/2), without cancellation for small angles.
    Ok(2.0 * r * (theta / 4.0).sin().powi(2))
}

/// `chord-sagitta`, inverse: the longest chord `L = 2 sqrt(2 r e - e^2)` whose error is `e`,
/// valid for `0 <= e <= r`.
pub fn chord_length(r: f64, e: f64) -> Result<f64, FormulaError> {
    let r = positive("arc radius", r)?;
    // The sagitta of a half circle is `r`, but the sine of some systems (Windows,
    // CamCraftLabs#1132) rounds it to just above: that much is `r`, more is an error.
    // The bound itself can overflow, so an infinite `e` is left for `within` to refuse.
    let rounded = if e.is_finite() && e > r && e <= r * (1.0 + 4.0 * f64::EPSILON) {
        r
    } else {
        e
    };
    let e = within("chord error", rounded, 0.0, r)?;
    Ok(2.0 * (e * (2.0 * r - e)).sqrt())
}

/// `spindle-speed-feed`: `n = 1000 Vc / (pi D)` in rev/min, `vc` in m/min, `d` in mm.
pub fn spindle_speed(vc: f64, d: f64) -> Result<f64, FormulaError> {
    let vc = positive("cutting speed", vc)?;
    let d = positive("diameter", d)?;
    Ok(1000.0 * vc / (PI * d))
}

/// `spindle-speed-feed`: `vf = fz z n` in mm/min.
pub fn table_feed(fz: f64, z: u32, n: f64) -> Result<f64, FormulaError> {
    let fz = positive("feed per tooth", fz)?;
    let n = positive("spindle speed", n)?;
    if z == 0 {
        return Err(FormulaError("number of teeth must be >= 1".into()));
    }
    Ok(fz * f64::from(z) * n)
}

/// The formula ids this crate implements, in the order of `data/formulas/formulas.jsonl`.
pub const IMPLEMENTED: [&str; 5] = [
    "scallop-ball-flat",
    "engagement-angle",
    "mean-chip-thickness",
    "chord-sagitta",
    "spindle-speed-feed",
];

#[cfg(test)]
mod tests;
