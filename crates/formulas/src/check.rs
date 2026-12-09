//! Formula checks in the shared finding form (CamCraftLabs#34): turns one comparison of a
//! CamCraft function with the independent formula into a `findings::Finding`.
//!
//! Provenance: the formula records of data/formulas/formulas.jsonl (CamCraftLabs#20) and the
//! shared form of crates/findings. Original design; the sources named in each rule are the
//! ones of the formula record.

use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};

/// The tool name in a finding.
pub const TOOL: &str = "formula-check";

/// A relative difference up to this value is floating-point noise, not a finding.
pub const AGREE: f64 = 1e-9;

/// One comparison: the largest relative difference of one CamCraft function from the
/// formula over a sweep, and the input where it was. The harness fills it from its rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    /// The label of the formula check, for example `scallop-ball-flat (inverse)`. It must
    /// be one of [`LABELS`].
    pub label: String,
    /// CamCraft's function, for example `tools::cutting::rpm_for`.
    pub camcraft_fn: String,
    pub cases: usize,
    pub max_rel: f64,
    /// The input with the largest difference.
    pub worst: String,
}

struct Rule {
    id: &'static str,
    label: &'static str,
    severity: Severity,
    what: &'static str,
    why: &'static str,
    /// Source document of the formula record, and the page when it is one number.
    document: &'static str,
    page: Option<u32>,
    /// (fix, trade-off, sure)
    fixes: &'static [(&'static str, &'static str, bool)],
}

const RULES: [Rule; 8] = [
    Rule {
        id: "FORMULA-SCALLOP-STEPOVER",
        label: "scallop-ball-flat (inverse)",
        severity: Severity::Costly,
        what: "The stepover for a cusp tolerance is larger than the exact formula gives",
        why: "A ball-end cutter leaves ridges (cusps) between passes. The exact stepover for a cusp of height h is 2 sqrt(2 R h - h^2). A shorter form, sqrt(8 R h), is close for small h but always gives a larger stepover, so the finished floor is rougher than the user asked for.",
        document: "Qu and Stucker 2001, STL-based Finish Machining of Rapid Manufacturing Parts and Tools (refs qu2001stlbased) (pdf page)",
        page: Some(4),
        fixes: &[
            (
                "Use the exact inverse, 2 sqrt(2 R h - h^2), for the stepover.",
                "Slightly smaller stepover, so a few more passes; the cusp then equals the tolerance.",
                true,
            ),
            (
                "Keep the short form and state in the setup that the cusp can be above the tolerance (up to about 0.5% for h/R below 0.01).",
                "No change to existing programs, but the tolerance is not a guarantee.",
                false,
            ),
        ],
    },
    Rule {
        id: "FORMULA-SCALLOP-CUSP",
        label: "scallop-ball-flat (cusp left)",
        severity: Severity::Costly,
        what: "The stepover leaves a cusp taller than the requested tolerance on a flat floor",
        why: "On a flat floor with parallel ball-end passes the cusp is h = R - sqrt(R^2 - (s/2)^2). When the stepover s comes from a short approximation, h comes out above the tolerance that the user set, so the surface can fail a finish check.",
        document: "Qu and Stucker 2001, STL-based Finish Machining of Rapid Manufacturing Parts and Tools (refs qu2001stlbased) (pdf page)",
        page: Some(4),
        fixes: &[
            (
                "Compute the stepover with the exact inverse of the cusp law.",
                "A few more passes for the same tolerance.",
                true,
            ),
            (
                "Ask for a tighter tolerance when the part has a finish requirement.",
                "Longer cycle time; the user must remember to do it.",
                false,
            ),
        ],
    },
    Rule {
        id: "FORMULA-ENGAGEMENT-ANGLE",
        label: "engagement-angle",
        severity: Severity::Costly,
        what: "The engagement angle from the radial width of cut differs from the formula",
        why: "The angle that one tooth stays in the cut is acos(1 - 2 ae/D). Feed and load limits use it, so a wrong angle gives a wrong tool load estimate and feeds that are too high or too low.",
        document: "Altintas, Manufacturing Automation, 2nd ed., Cambridge University Press, pdf p.56-58",
        page: None,
        fixes: &[(
            "Compute the angle with acos(1 - 2 ae/D) and clamp the argument to [-1, 1].",
            "Programs that used the old value get other feeds.",
            true,
        )],
    },
    Rule {
        id: "FORMULA-ENGAGEMENT-WIDTH",
        label: "engagement-angle (inverse)",
        severity: Severity::Costly,
        what: "The width of cut from an engagement angle differs from the formula",
        why: "The radial width for an angle phi is D (1 - cos phi) / 2. A wrong value here sets the stepover wrong when the user limits the load by angle.",
        document: "Altintas, Manufacturing Automation, 2nd ed., Cambridge University Press, pdf p.56-58",
        page: None,
        fixes: &[(
            "Compute the width with D (1 - cos phi) / 2.",
            "Programs that used the old value get another stepover.",
            true,
        )],
    },
    Rule {
        id: "FORMULA-MEAN-CHIP",
        label: "mean-chip-thickness",
        severity: Severity::WillFail,
        what: "The mean chip thickness differs from the formula",
        why: "The mean chip thickness fz (1 - cos phi) / phi tells how thick the chip is on average. A tool that cuts a chip that is too thin rubs and wears; one that is too thick can break. A wrong value moves the feed away from the safe range.",
        document: "Altintas, Manufacturing Automation, 2nd ed., Cambridge University Press (pdf page)",
        page: Some(52),
        fixes: &[(
            "Use hm = fz (1 - cos phi) / phi with phi from the engagement angle.",
            "Feeds that were set from the old value change, so cutting data must be checked again.",
            true,
        )],
    },
    Rule {
        id: "FORMULA-CHORD-SAGITTA",
        label: "chord-sagitta",
        severity: Severity::Costly,
        what: "The chord error of a flattened arc differs from the formula",
        why: "An arc cut into straight chords misses the true arc by r (1 - cos(theta/2)). If the reported error is smaller than the real one, the part can be out of tolerance while the report says it is good.",
        document: "Smith, CNC Machining Technology, 1st ed., one-volume edition, Springer-Verlag, 1993: maximum allowable chordal deviation (printed page)",
        page: Some(295),
        fixes: &[
            (
                "Compute the error from the radius and the chord angle with the formula.",
                "The reported error may rise, and more chords may be needed to stay in tolerance.",
                true,
            ),
            (
                "If the difference is a margin that is added on purpose, write the margin in the function and its tests.",
                "Documentation only; the number stays as it is.",
                false,
            ),
        ],
    },
    Rule {
        id: "FORMULA-SPINDLE-SPEED",
        label: "spindle-speed-feed (n)",
        severity: Severity::WillFail,
        what: "The spindle speed from the cutting speed differs from the formula",
        why: "The spindle speed is n = 1000 Vc / (pi D) rev/min. A speed that is too high burns the tool and one that is too low rubs the cut; a wrong number is a wrong cutting speed on every operation that uses it.",
        document: "Oberg et al., Machinery's Handbook, 28th ed., Industrial Press (pdf page)",
        page: Some(993),
        fixes: &[(
            "Use n = 1000 Vc / (pi D) with Vc in m/min and D in mm.",
            "Programs that used the old value get another speed.",
            true,
        )],
    },
    Rule {
        id: "FORMULA-TABLE-FEED",
        label: "spindle-speed-feed (vf)",
        severity: Severity::WillFail,
        what: "The table feed from the chip load differs from the formula",
        why: "The table feed is vf = fz z n mm/min. A feed that is too high breaks the tool and one that is too low rubs; a wrong number changes the chip load on every operation that uses it.",
        document: "Fitzpatrick, Machining and CNC Technology, 3rd ed., McGraw-Hill, 2014: table feed from feed per tooth, teeth and spindle speed (printed page)",
        page: Some(769),
        fixes: &[(
            "Use vf = fz z n with fz in mm per tooth, z teeth and n in rev/min.",
            "Programs that used the old value get another feed.",
            true,
        )],
    },
];

/// The check labels that a comparison may carry.
pub const LABELS: [&str; 8] = [
    "scallop-ball-flat (inverse)",
    "scallop-ball-flat (cusp left)",
    "engagement-angle",
    "engagement-angle (inverse)",
    "mean-chip-thickness",
    "chord-sagitta",
    "spindle-speed-feed (n)",
    "spindle-speed-feed (vf)",
];

/// The rule ids, in the order of [`LABELS`].
pub fn rule_ids() -> Vec<&'static str> {
    RULES.iter().map(|r| r.id).collect()
}

/// The finding for one comparison, or `None` when CamCraft agrees with the formula
/// (relative difference at most `tol`). An unknown label, or a difference that is not a
/// finite number, is an error: the check could not be made.
pub fn finding(c: &Comparison, tol: f64) -> Result<Option<Finding>, String> {
    let rule = RULES
        .iter()
        .find(|r| r.label == c.label)
        .ok_or_else(|| format!("formula check: unknown label `{}`", c.label))?;
    if c.cases == 0 || !c.max_rel.is_finite() {
        return Err(format!(
            "formula check {}: no valid comparison ({} cases, difference {})",
            c.label, c.cases, c.max_rel
        ));
    }
    if c.max_rel <= tol {
        return Ok(None);
    }
    Ok(Some(Finding {
        tool: TOOL.into(),
        rule_id: rule.id.into(),
        severity: rule.severity,
        what: rule.what.into(),
        location: Location {
            detail: Some(format!(
                "CamCraft function {}, worst input {}",
                c.camcraft_fn, c.worst
            )),
            ..Location::default()
        },
        why: Why {
            text: rule.why.into(),
            measured: Some(format!(
                "relative difference {:.3e} (worst of {} inputs)",
                c.max_rel, c.cases
            )),
            limit: Some(format!("{tol:e}")),
            source: Source {
                document: Some(rule.document.into()),
                page: rule.page,
                ncfact: None,
            },
        },
        suggestions: rule
            .fixes
            .iter()
            .map(|(fix, trade_off, sure)| Suggestion {
                fix: (*fix).into(),
                trade_off: (*trade_off).into(),
                confidence: if *sure {
                    Confidence::Sure
                } else {
                    Confidence::Unsure
                },
            })
            .collect(),
        no_safe_suggestion: None,
    }))
}

/// All findings of a list of comparisons; fails on the first comparison that could not be made.
pub fn findings(list: &[Comparison], tol: f64) -> Result<Vec<Finding>, String> {
    let mut out = Vec::new();
    for c in list {
        out.extend(finding(c, tol)?);
    }
    Ok(out)
}

/// The CamCraft function a formula finding names, from its location detail
/// (`CamCraft function <function>, worst input <input>`, the form [`finding`]
/// writes). A card matches a finding against its baseline by rule id plus this
/// function: one rule covers more than one function, so the rule id alone is
/// not a key. An error when the finding does not carry the form: the report
/// then is not one of these findings, and the caller fails rather than guesses.
pub fn camcraft_fn_of(f: &Finding) -> Result<&str, String> {
    let detail = f
        .location
        .detail
        .as_deref()
        .ok_or_else(|| format!("{}: no location detail", f.rule_id))?;
    let rest = detail.strip_prefix("CamCraft function ").ok_or_else(|| {
        format!(
            "{}: location detail names no CamCraft function: `{detail}`",
            f.rule_id
        )
    })?;
    let (func, _) = rest.split_once(", worst input ").ok_or_else(|| {
        format!(
            "{}: location detail carries no worst input: `{detail}`",
            f.rule_id
        )
    })?;
    if func.is_empty() {
        return Err(format!(
            "{}: empty CamCraft function in `{detail}`",
            f.rule_id
        ));
    }
    Ok(func)
}

/// The relative difference a formula finding measured, from its `why.measured`
/// (`relative difference <number> (worst of <n> inputs)`, the form [`finding`]
/// writes). A card compares it with the baseline's measurement of the same
/// rule and function: `also at the base` holds only when this difference is no
/// larger than the baseline's. An error when the finding does not carry the
/// form, as in [`camcraft_fn_of`].
pub fn measured_rel_of(f: &Finding) -> Result<f64, String> {
    let m = f
        .why
        .measured
        .as_deref()
        .ok_or_else(|| format!("{}: no measured value", f.rule_id))?;
    let num = m
        .strip_prefix("relative difference ")
        .and_then(|r| r.split_whitespace().next())
        .ok_or_else(|| {
            format!(
                "{}: measured value is no relative difference: `{m}`",
                f.rule_id
            )
        })?;
    num.parse()
        .map_err(|_| format!("{}: measured value is no number: `{num}`", f.rule_id))
}

#[cfg(test)]
mod tests;
