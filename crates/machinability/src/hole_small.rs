//! MACH-HOLE-SMALL: a drilled hole smaller than a practical drill (CamCraftLabs#637).
//! Provenance: small drills break easily and about 3 mm is the lower limit: Bralla, Design for
//! Manufacturability Handbook, 2nd ed., p. 4.50; when it is costly and how the limit follows the
//! smallest tool are our own choices.

use crate::brep::Brep;
use crate::cyl;
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use crate::text::{f1, f2, tr};
use findings::Severity;

pub const RULE: &str = "MACH-HOLE-SMALL";

/// A hole this much under the limit (mm) still counts as the limit: a D3 hole of a STEP file in
/// inches is not exactly 3.
const SLACK: f64 = 1e-3;

/// The smallest practical drill diameter in mm: `min_drill`, or the diameter of the smallest tool
/// when that is smaller. A shop that sets a 1 mm end mill (molds and dies) uses small drills too.
pub fn limit(s: &Settings) -> f64 {
    s.min_drill.min(2.0 * s.tool_min_radius)
}

/// One finding for each hole under the limit: a note, and costly when the hole is also deeper than
/// `max_hole_ratio` diameters or the material is tough. `s` has the limits of the material `m`.
pub fn check(rules: &Rules, brep: &Brep, s: &Settings, m: &Material) -> Vec<Hit> {
    let limit = limit(s);
    let mut out = Vec::new();
    for g in cyl::groups(brep).into_iter().filter(|g| g.is_hole()) {
        let d = 2.0 * g.radius;
        if d >= limit - SLACK {
            continue;
        }
        // The slack of a billionth keeps the round-off of a turned part from flipping the
        // answer at the limit (CamCraftLabs#1212).
        let deep = g.depth / d > s.max_hole_ratio + 1e-9;
        // No number of this one hole here: equal holes group by their reason text.
        let mut reasons = Vec::new();
        if deep {
            reasons.push(tr!("hole.small.deep", ratio = s.max_hole_ratio));
        }
        if m.is_tough() {
            reasons.push(tr!("hole.small.tough", material = m.name));
        }
        let reasons = match reasons.as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            [a, b, ..] => Some(tr!("list.and", list = a, last = b)),
        };
        let (severity, extra) = match reasons {
            None => (Severity::Note, String::new()),
            Some(r) => (Severity::Costly, tr!("hole.small.why", reasons = r)),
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
