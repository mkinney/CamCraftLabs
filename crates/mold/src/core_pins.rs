//! MOLD-CORE-PIN (CamCraftLabs#610): a round hole along the pull is formed by a steel pin that
//! the melt pushes sideways. Its depth against its diameter, blind (pin held at one end) or
//! through (held at both ends), against the limits of data/mold/rules.json: Ticona TDM-1 p. 62
//! (blind 3 x, 2 x under 1/2 in; through about twice that) and Bayer, Part and Mold Design
//! p. 33 (blind 3:1, through typically 6:1).
//! Provenance: our own code; the numbers and their sources are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::Brep;
use machinability::cyl::CylGroup;
use machinability::geom::{V, dot};

/// A hole counts as along the pull when its axis is within this cosine of the pull.
const ALONG: f64 = 0.9999;

/// The limits of MOLD-CORE-PIN, read from the rule table.
struct Limits {
    blind: f64,
    blind_small: f64,
    small_dia: f64,
    through: f64,
    through_note: f64,
}

fn limits(rules: &Rules) -> Result<Limits, String> {
    let l = |k: &str| rules.limit("MOLD-CORE-PIN", k);
    Ok(Limits {
        blind: l("blind_ratio")?,
        blind_small: l("blind_small_ratio")?,
        small_dia: l("small_dia_mm")?,
        through: l("through_ratio")?,
        through_note: l("through_small_note_ratio")?,
    })
}

/// What one hole gives: the severity and the limit it passes, or None within the limits.
fn judge(lim: &Limits, d: f64, ratio: f64, blind: bool) -> Option<(Severity, f64)> {
    let small = d < lim.small_dia - 1e-9;
    let over = |x: f64| ratio > x + 1e-6;
    if blind {
        let max = if small { lim.blind_small } else { lim.blind };
        return over(max).then_some((Severity::Costly, max));
    }
    if over(lim.through) {
        Some((Severity::Costly, lim.through))
    } else if small && over(lim.through_note) {
        Some((Severity::Note, lim.through_note))
    } else {
        None
    }
}

/// MOLD-CORE-PIN for each hole along the pull. `holes` are the round holes of the part
/// (`cyl::groups` filtered by `is_hole`); a hole across the pull is a side action's core and is
/// not judged here.
pub fn check(rules: &Rules, brep: &Brep, holes: &[CylGroup], pull: V) -> Result<Vec<Hit>, String> {
    let lim = limits(rules)?;
    let mut out = Vec::new();
    for g in holes {
        let d = 2.0 * g.radius;
        if !(d.is_finite() && d > 0.0 && g.depth.is_finite()) || dot(g.axis, pull).abs() < ALONG {
            continue;
        }
        let ratio = g.depth / d;
        let blind = machinability::holes::is_blind(brep, g);
        let Some((severity, max)) = judge(&lim, d, ratio, blind) else {
            continue;
        };
        let kind = if blind { "blind" } else { "through" };
        let size = if d < lim.small_dia - 1e-9 {
            format!("under {} mm", lim.small_dia)
        } else {
            format!("{} mm or more", lim.small_dia)
        };
        let extra = if blind {
            format!("A blind core of diameter {size} may be at most {max} x its diameter deep.")
        } else if severity == Severity::Note {
            format!(
                "A through core under {} mm is held at both ends; past {max} x its diameter (our own note level, twice the small blind limit) it may bend, past {} x it costs.",
                lim.small_dia, lim.through
            )
        } else {
            format!("A through core is held at both ends; up to {max} x its diameter.")
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-CORE-PIN",
                severity: Some(severity),
                what: format!(
                    "{kind} hole D{d:.2} x {:.1} mm deep at faces {}: {ratio:.1} x its diameter",
                    g.depth,
                    face_list(&g.faces)
                ),
                detail: format!("faces {} near {}", face_list(&g.faces), p3(g.centre)),
                measure: Some((
                    format!("depth {ratio:.1} x diameter"),
                    format!("at most {max} x for a {kind} hole of diameter {size}"),
                )),
                extra,
                first_fix: None,
                faces: g.faces.clone(),
                at: g.centre,
            },
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIM: Limits = Limits {
        blind: 3.0,
        blind_small: 2.0,
        small_dia: 12.7,
        through: 6.0,
        through_note: 4.0,
    };

    #[test]
    fn the_examples_of_the_issue_are_judged_as_it_says() {
        // Blind D4 x 12: 3 x, over the small limit of 2 x.
        assert_eq!(judge(&LIM, 4.0, 3.0, true), Some((Severity::Costly, 2.0)));
        // Blind D4 x 8 and D16 x 40 pass.
        assert_eq!(judge(&LIM, 4.0, 2.0, true), None);
        assert_eq!(judge(&LIM, 16.0, 2.5, true), None);
        // Through D3 x 24 (8 x) costs; D8 x 24 (3 x) passes.
        assert_eq!(judge(&LIM, 3.0, 8.0, false), Some((Severity::Costly, 6.0)));
        assert_eq!(judge(&LIM, 8.0, 3.0, false), None);
    }

    #[test]
    fn a_small_through_hole_between_four_and_six_is_a_note_and_a_large_one_passes() {
        assert_eq!(judge(&LIM, 5.0, 5.0, false), Some((Severity::Note, 4.0)));
        assert_eq!(judge(&LIM, 13.0, 5.0, false), None);
        assert_eq!(judge(&LIM, 13.0, 3.5, true), Some((Severity::Costly, 3.0)));
    }
}
