//! MOLD-TEXT (CamCraftLabs#620): molded lettering, judged as one group per logo or label. Keep
//! the strokes shallow, at least twice as wide as they are high, with sloped side walls (Bayer,
//! Part and Mold Design: Thermoplastics p. 40), and at least 0.5 mm wide (the service guides).
//! Provenance: our own code; the numbers and their sources are in data/mold/rules.json.

use crate::catalog::{f1, f2, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, hit};
use crate::rules::Rules;
use crate::text_find::Lettering;
use findings::Severity;

/// The checks whose findings a MOLD-TEXT note stands for on the lettering's faces.
pub const COVERS: [&str; 2] = ["MOLD-DRAFT", "MOLD-CORNER"];

/// The limits of MOLD-TEXT, read from the rule table.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_height: f64,
    pub min_wall_deg: f64,
    pub stroke_per_height: f64,
    pub min_stroke: f64,
}

pub fn limits(rules: &Rules) -> Result<Limits, String> {
    let l = |k: &str| rules.limit("MOLD-TEXT", k);
    Ok(Limits {
        max_height: l("max_height_mm")?,
        min_wall_deg: l("min_wall_deg")?,
        stroke_per_height: l("stroke_per_height")?,
        min_stroke: l("min_stroke_mm")?,
    })
}

/// What a piece of lettering breaks, in words; empty when it keeps every limit.
pub fn judge(lim: &Limits, height: f64, stroke: f64, wall_deg: f64) -> Vec<String> {
    let mut out = Vec::new();
    if height > lim.max_height + 1e-6 {
        out.push(tr!("text.high", height = f2(height), max = lim.max_height));
    }
    let need = lim.stroke_per_height * height;
    if stroke < need - 1e-6 {
        out.push(tr!(
            "text.narrow",
            stroke = f2(stroke),
            ratio = lim.stroke_per_height,
            min = f2(need)
        ));
    }
    if stroke < lim.min_stroke - 1e-6 {
        out.push(tr!("text.fine", stroke = f2(stroke), min = lim.min_stroke));
    }
    if wall_deg < lim.min_wall_deg - 0.05 {
        out.push(tr!(
            "text.steep",
            deg = f1(wall_deg),
            min = lim.min_wall_deg
        ));
    }
    out
}

/// The word for a severity inside a sentence, in the language of the texts.
fn severity(worst: Severity) -> &'static str {
    t(match worst {
        Severity::Unsafe => "text.worst.unsafe",
        Severity::WillFail => "text.worst.will_fail",
        Severity::Costly => "text.worst.costly",
        Severity::Note => "text.worst.note",
    })
}

/// Folds the findings `hidden` (MOLD-DRAFT and MOLD-CORNER on the lettering's faces) into its
/// MOLD-TEXT note: the note takes the most serious severity of them, never a lower one than it
/// had, and says how many of each it stands for and what they measured.
pub fn fold(note: &mut Hit, hidden: &[Hit]) {
    if hidden.is_empty() {
        return;
    }
    let worst = hidden
        .iter()
        .map(|h| h.finding.severity)
        .fold(note.finding.severity, Ord::min);
    note.finding.severity = worst;
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for h in hidden {
        let rule = h.finding.rule_id.as_str();
        match counts.iter_mut().find(|(r, _)| *r == rule) {
            Some((_, n)) => *n += 1,
            None => counts.push((rule, 1)),
        }
    }
    let counted = counts
        .iter()
        .map(|(r, n)| format!("{n} {r}"))
        .reduce(|a, b| tr!("text.and", a = a, b = b))
        .unwrap_or_default();
    let each: Vec<String> = hidden
        .iter()
        .map(|h| match &h.finding.why.measured {
            Some(m) => format!("{} ({m})", h.finding.what),
            None => h.finding.what.clone(),
        })
        .collect();
    note.finding.why.text.push(' ');
    note.finding.why.text.push_str(&tr!(
        "text.folded",
        counted = counted,
        worst = severity(worst),
        each = each.join("; ")
    ));
}

/// One MOLD-TEXT note for each piece of lettering that breaks a limit, with the faces that it
/// covers (the strokes' caps and walls).
pub fn check(rules: &Rules, found: &[Lettering]) -> Result<Vec<(Hit, Vec<usize>)>, String> {
    let lim = limits(rules)?;
    let mut out = Vec::new();
    for g in found {
        let broken = judge(&lim, g.height, g.stroke, g.wall_deg);
        if broken.is_empty() {
            continue;
        }
        let faces = g.faces();
        let (what, measure) = if g.raised {
            ("text.raised.what", "text.raised.measure")
        } else {
            ("text.sunk.what", "text.sunk.measure")
        };
        let extra = tr!("text.why", draft = COVERS[0], corner = COVERS[1]);
        let note = hit(
            rules,
            HitSpec {
                rule: "MOLD-TEXT",
                severity: None,
                what: tr!(
                    what,
                    n = g.islands.len(),
                    base = g.base,
                    broken = broken.join("; ")
                ),
                detail: faces_near(&faces, g.at),
                measure: Some((
                    tr!(
                        measure,
                        height = f2(g.height),
                        stroke = f2(g.stroke),
                        deg = f1(g.wall_deg)
                    ),
                    tr!(
                        "text.limit",
                        max = lim.max_height,
                        ratio = lim.stroke_per_height,
                        stroke = lim.min_stroke,
                        deg = lim.min_wall_deg
                    ),
                )),
                extra,
                first_fix: None,
                faces: faces.clone(),
                at: g.at,
            },
        );
        out.push((note, faces));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIM: Limits = Limits {
        max_height: 0.25,
        min_wall_deg: 30.0,
        stroke_per_height: 2.0,
        min_stroke: 0.5,
    };

    #[test]
    fn the_examples_of_the_issue_are_judged_as_it_says() {
        // 0.8 mm high, stroke 0.6, straight sides: too high, too narrow for its height, steep.
        let b = judge(&LIM, 0.8, 0.6, 0.0);
        assert_eq!(b.len(), 3, "{b:?}");
        // 0.25 mm high, stroke 0.6, sides sloped 30 deg: passes.
        assert!(judge(&LIM, 0.25, 0.6, 30.0).is_empty());
    }

    #[test]
    fn a_shallow_stroke_under_half_a_millimetre_is_too_fine() {
        let b = judge(&LIM, 0.2, 0.45, 35.0);
        assert_eq!(b.len(), 1, "{b:?}");
        assert!(b[0].contains("under 0.5 mm"), "{b:?}");
    }
}
