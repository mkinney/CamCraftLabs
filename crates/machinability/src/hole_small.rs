//! MACH-HOLE-SMALL: a drilled hole smaller than a practical drill (CamCraftLabs#637, #1617).
//! Provenance: small drills break easily: Bralla, Design for Manufacturability Handbook, 2nd ed.,
//! p. 4.50, which gives about 3 mm as a convenient lower limit for production. Our own limits lie
//! lower: a note under 2.5 mm and costly under 1 mm (docs/decisions/1617-hole-small-limits.md);
//! that the limit follows the smallest tool is our own choice too.

use crate::brep::Brep;
use crate::cyl;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use crate::text::{f1, f2, tr};
use findings::Severity;

pub const RULE: &str = "MACH-HOLE-SMALL";

/// A hole this much under the limit (mm) still counts as the limit: a D3 hole of a STEP file in
/// inches is not exactly 3.
const SLACK: f64 = 1e-3;
/// The least hole for production, in mm: Bralla, p. 4.50.
const PRODUCTION: f64 = 3.0;
/// Under this diameter (mm) the hole is costly, whatever its depth and material: our own number.
const COSTLY: f64 = 1.0;

/// The smallest practical drill diameter in mm: `min_drill`, or the diameter of the smallest tool
/// when that is smaller. A shop that sets a 1 mm end mill (molds and dies) uses small drills too.
pub fn limit(s: &Settings) -> f64 {
    s.min_drill.min(2.0 * s.tool_min_radius)
}

/// The smallest drill, in mm, for a hole that we advise to add for a pin or a screw: as [`limit`], but
/// no smaller than the source's 3 mm for production unless the smallest tool is.
pub fn for_new_holes(s: &Settings) -> f64 {
    s.min_drill.max(PRODUCTION).min(2.0 * s.tool_min_radius)
}

/// One finding for each hole under the limit: a note, and costly under [`COSTLY`]. How deep the
/// hole is and what it is made of have rules of their own (MACH-HOLE-DEEP, MACH-MATERIAL).
pub fn check(rules: &Rules, brep: &Brep, s: &Settings) -> Vec<Hit> {
    let limit = limit(s);
    let mut out = Vec::new();
    for g in cyl::groups(brep).into_iter().filter(|g| g.is_hole()) {
        let d = 2.0 * g.radius;
        if d >= limit - SLACK {
            continue;
        }
        let (severity, extra) = if d < COSTLY - SLACK {
            (Severity::Costly, tr!("hole.small.why", limit = COSTLY))
        } else {
            (Severity::Note, String::new())
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: Some(severity),
                what: tr!("hole.deep.what", d = f2(d), depth = f1(g.depth)),
                detail: crate::holes::place(d, g.centre),
                measure: Some((
                    tr!("hole.size.measure", d = f2(d)),
                    tr!("hole.small.limit", d = limit),
                )),
                extra,
                at: g.centre,
                faces: g.faces,
            },
        ));
    }
    out
}

#[cfg(test)]
#[path = "hole_small_tests.rs"]
mod tests;
