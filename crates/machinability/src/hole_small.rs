//! MACH-HOLE-SMALL: a drilled hole smaller than a practical drill (CamCraftLabs#637).
//! Provenance: small drills break easily and about 3 mm is the lower limit: Bralla, Design for
//! Manufacturability Handbook, 2nd ed., p. 4.50; when it is costly and how the limit follows the
//! smallest tool are our own choices.

use crate::brep::Brep;
use crate::cyl;
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::tapdrills;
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
        let deep = g.depth / d > s.max_hole_ratio;
        // No number of this one hole here: equal holes group by their reason text.
        let mut reasons = Vec::new();
        if deep {
            reasons.push(format!(
                "the hole is deeper than {} x its diameter",
                s.max_hole_ratio
            ));
        }
        if m.is_tough() {
            reasons.push(format!("{} work-hardens or is tough", m.name));
        }
        let (severity, extra) = if reasons.is_empty() {
            (Severity::Note, String::new())
        } else {
            (
                Severity::Costly,
                format!("It is costly here because {}.", reasons.join(" and ")),
            )
        };
        let tap = tapdrills::thread_for(d)
            .map(|t| format!(" (tap drill for {t})"))
            .unwrap_or_default();
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: Some(severity),
                what: format!("D{d:.2} hole, {:.1} mm deep", g.depth),
                detail: format!("hole D{d:.2}{tap} at {}", p3(g.centre)),
                measure: Some((format!("D{d:.2} mm"), format!("D{limit} mm or more"))),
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
