//! MOLD-TEXT (CamCraftLabs#620): molded lettering, judged as one group per logo or label. Keep
//! the strokes shallow, at least twice as wide as they are high, with sloped side walls (Bayer,
//! Part and Mold Design: Thermoplastics p. 40), and at least 0.5 mm wide (the service guides).
//! Provenance: our own code; the numbers and their sources are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::text_find::Lettering;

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
        out.push(format!("{height:.2} mm high, over {} mm", lim.max_height));
    }
    let need = lim.stroke_per_height * height;
    if stroke < need - 1e-6 {
        out.push(format!(
            "stroke {stroke:.2} mm, under {} x the height ({need:.2} mm)",
            lim.stroke_per_height
        ));
    }
    if stroke < lim.min_stroke - 1e-6 {
        out.push(format!(
            "stroke {stroke:.2} mm, under {} mm",
            lim.min_stroke
        ));
    }
    if wall_deg < lim.min_wall_deg - 0.05 {
        out.push(format!(
            "side walls {wall_deg:.1} deg, steeper than {} deg of draft",
            lim.min_wall_deg
        ));
    }
    out
}

/// One MOLD-TEXT note for each piece of lettering that breaks a limit, and the faces that the
/// notes cover (the strokes' caps and walls), which MOLD-DRAFT and MOLD-CORNER leave out.
pub fn check(rules: &Rules, found: &[Lettering]) -> Result<(Vec<Hit>, Vec<usize>), String> {
    let lim = limits(rules)?;
    let (mut out, mut covered) = (Vec::new(), Vec::new());
    for g in found {
        let broken = judge(&lim, g.height, g.stroke, g.wall_deg);
        if broken.is_empty() {
            continue;
        }
        let faces = g.faces();
        let kind = if g.raised { "raised" } else { "sunk" };
        let extra = format!(
            "This note stands for the lettering's side walls and inside corners: {} do not list its faces again.",
            COVERS.join(" and ")
        );
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-TEXT",
                severity: None,
                what: format!(
                    "{kind} lettering of {} strokes on face F{}: {}",
                    g.islands.len(),
                    g.base,
                    broken.join("; ")
                ),
                detail: format!("faces {} near {}", face_list(&faces), p3(g.at)),
                measure: Some((
                    format!(
                        "{:.2} mm {}, stroke {:.2} mm, side walls {:.1} deg",
                        g.height,
                        if g.raised { "high" } else { "deep" },
                        g.stroke,
                        g.wall_deg
                    ),
                    format!(
                        "at most {} mm; stroke at least {} x the height and at least {} mm; side walls at least {} deg",
                        lim.max_height, lim.stroke_per_height, lim.min_stroke, lim.min_wall_deg
                    ),
                )),
                extra,
                first_fix: None,
                faces: faces.clone(),
                at: g.at,
            },
        ));
        covered.extend(faces);
    }
    covered.sort_unstable();
    covered.dedup();
    Ok((out, covered))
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
