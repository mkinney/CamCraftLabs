//! MOLD-SNAP (CamCraftLabs#615): the bending strain of a picked straight snap-fit arm as it goes
//! over its hook, `3 x Y x h / (2 x L^2)` (Ticona TDM-1 p. 67, Fig. 9.01), against the short-term
//! strain of its plastic for one assembly, and about 60 % of that for repeated use (Bayer, Part
//! and Mold Design p. 86, Table 4-1).
//! Provenance: our own code and our own measure of the arm from its faces; the formula, the
//! limits and their sources are in data/mold/rules.json; the method is in
//! docs/decisions/615-snap-fit.md.

#[path = "snap_arm.rs"]
mod arm;

pub use arm::{Arm, measure};

use crate::catalog::{f1, f2, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::Brep;

const RULE: &str = "MOLD-SNAP";
/// The strain limit of each plastic of data/mold/materials.json that has a row in Bayer Table
/// 4-1 (p. 86): (material id, key in rules.json, id of the text that names the table's row). The
/// table has one `PA` row (not PA6 against PA66) and one row for PA with 30 % glass; the glass
/// share of the `-gf` plastics is not in materials.json, so they take that row, dry (the
/// conditioned value is higher). PC/ABS has a row in the table and no plastic here yet.
pub const STRAIN_KEYS: [(&str, &str, &str); 6] = [
    ("abs", "strain_abs_pct", "snap.row.abs"),
    ("pc", "strain_pc_pct", "snap.row.pc"),
    ("pa6", "strain_pa_dry_pct", "snap.row.pa"),
    ("pa66", "strain_pa_dry_pct", "snap.row.pa"),
    ("pa6-gf", "strain_pa_gf30_dry_pct", "snap.row.pa_glass"),
    ("pa66-gf", "strain_pa_gf30_dry_pct", "snap.row.pa_glass"),
];

/// The strain limits of a plastic in per cent: (one assembly, repeated use), or None when the
/// table has no cited limit for it.
pub fn limits(rules: &Rules, material: &str) -> Result<Option<(f64, f64)>, String> {
    let share = rules.limit(RULE, "repeated_share")?;
    let Some((_, key, _)) = STRAIN_KEYS.iter().find(|(m, _, _)| *m == material) else {
        return Ok(None);
    };
    let once = rules.limit(RULE, key)?;
    Ok(Some((once, once * share)))
}

/// The row of Bayer Table 4-1 that a plastic takes its limit from.
fn row_of(material: &str) -> Option<&'static str> {
    STRAIN_KEYS
        .iter()
        .find(|(m, _, _)| *m == material)
        .map(|(_, _, row)| t(row))
}

/// The severity and the words of one arm's strain against the limits.
pub fn judge(strain: f64, lim: Option<(f64, f64)>) -> (Severity, &'static str) {
    match lim {
        None => (Severity::Note, t("snap.verdict.unknown")),
        Some((once, _)) if strain > once + 1e-9 => (Severity::WillFail, t("snap.verdict.breaks")),
        Some((_, many)) if strain > many + 1e-9 => (Severity::Note, t("snap.verdict.once")),
        Some(_) => (Severity::Note, t("snap.verdict.many")),
    }
}

/// MOLD-SNAP for each picked arm (`arms`: the face ids of each arm) in `material`.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    arms: &[Vec<usize>],
    material: &str,
) -> Result<Vec<Hit>, String> {
    let lim = limits(rules, material)?;
    let mut out = Vec::new();
    for ids in arms {
        let arm = measure(brep, ids)?;
        let strain = arm.strain_pct();
        if !strain.is_finite() {
            return Err(tr!("snap.no_strain", faces = face_list(ids)));
        }
        let (severity, verdict) = judge(strain, lim);
        let sizes = tr!(
            "snap.sizes",
            l = f1(arm.length),
            h = f2(arm.thickness),
            y = f2(arm.overlap)
        );
        let row = row_of(material).unwrap_or(material);
        let faces = face_list(ids);
        // The limit is in `what` too: the plugin panel shows `what`, not `why.limit`.
        let (what, limit, extra) = match lim {
            Some((once, many)) => (
                tr!(
                    "snap.what",
                    faces = faces,
                    strain = f2(strain),
                    sizes = sizes,
                    once = once,
                    many = f2(many),
                    material = material,
                    row = row,
                    verdict = verdict
                ),
                tr!(
                    "snap.limit",
                    once = once,
                    many = f2(many),
                    material = material,
                    row = row
                ),
                tr!(
                    "snap.why",
                    sizes = sizes,
                    strain = f2(strain),
                    verdict = verdict
                ),
            ),
            None => (
                tr!(
                    "snap.unknown.what",
                    faces = faces,
                    strain = f2(strain),
                    sizes = sizes,
                    verdict = verdict
                ),
                tr!("snap.unknown.limit", material = material),
                tr!(
                    "snap.unknown.why",
                    sizes = sizes,
                    strain = f2(strain),
                    verdict = verdict
                ),
            ),
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: Some(severity),
                what,
                detail: faces_near(ids, arm.at),
                measure: Some((
                    tr!("snap.measure", strain = f2(strain), sizes = sizes),
                    limit,
                )),
                extra,
                first_fix: None,
                faces: ids.clone(),
                at: arm.at,
            },
        ));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "snap_tests.rs"]
mod tests;
