//! The part check for rotational molding of plastic powder (CamCraftLabs#618): a hollow part
//! (tank, bin, float, case) in HDPE or LDPE, checked on its outside skin, the side that the mold
//! forms, by the ROTO-* rules (corner radius and angle, least wall, rib and passage width, solid
//! bosses, flat panels) and the undercut and draft rules of the injection check. No gate,
//! runner, shot, clamp or weld-line rule applies: the mold is charged with powder. `mold make`
//! refuses the process.
//! Provenance: our own code; the limits and their sources are in data/mold/ (AMCP 706-312,
//! Engineering Design Handbook: Rotational Molding of Plastic Powders, 1975) and
//! docs/decisions/618-rotational-molding.md.

use crate::check::{Check, Mark};
use crate::data::{Row, processes};
use crate::hit::Hit;
use crate::material::Material;
use crate::rules::rules;
use crate::sample::Field;
use crate::settings::{Settings, label};
use crate::topo::adjacency;
use crate::{bosses, draft, rotational_part as part, rotational_size as size, undercut};
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{Mesh, dot, len, unit};
use serde_json::json;

/// The process id of data/mold/processes.json.
pub const PROCESS: &str = "rotational";

/// The material when none is given: the first of the process row.
pub const DEFAULT_MATERIAL: &str = "hdpe";

/// The rules of the rotational part check.
pub const PART_RULES: [&str; 8] = [
    "MOLD-UNDERCUT",
    "MOLD-DRAFT",
    "ROTO-CORNER",
    "ROTO-ANGLE",
    "ROTO-WALL",
    "ROTO-PASSAGE",
    "ROTO-BOSS",
    "ROTO-PANEL",
];

/// Why `mold make` makes no mold for this process.
pub const MAKE_REFUSED: &str = "process rotational: mold make does not make a rotational mold. Rotational molding turns a closed hollow mold charged with powder; it has no gate, runner, shot or clamp, so the injection, casting and silicone molds of mold make do not apply. Run mold check with --process rotational for the part rules.";

pub fn is_rotational(process: &str) -> bool {
    process == PROCESS
}

/// `mold make` refuses rotational molding with the reason.
pub fn refuse_make(process: &str) -> Result<(), String> {
    if is_rotational(process) {
        return Err(MAKE_REFUSED.into());
    }
    Ok(())
}

/// The process row.
pub fn row() -> Result<Row, String> {
    processes()?
        .rows
        .remove(PROCESS)
        .ok_or(format!("processes.json has no row {PROCESS}"))
}

/// The plastics that the process takes.
pub fn materials() -> Result<Vec<String>, String> {
    Ok(row()?.materials)
}

/// The plastic with this id, when the process takes it (case does not matter).
pub fn material(id: &str) -> Result<(String, Material), String> {
    let ids = materials()?;
    let key = id.trim().to_ascii_lowercase();
    if !ids.contains(&key) {
        return Err(format!(
            "material '{id}': process {PROCESS} takes {}",
            ids.join(", ")
        ));
    }
    crate::material::lookup(&key)
}

pub fn check(file: &str, brep: &Brep, s: &Settings) -> Result<Check, String> {
    let rules = rules()?;
    let (mat_id, mat) = material(&s.material)?;
    if len(s.pull) < 1e-9 || s.pull.iter().any(|x| !x.is_finite()) {
        return Err("the pull direction must not be zero".into());
    }
    if !(s.spacing.is_finite() && s.spacing > 0.0) {
        return Err("the sample spacing must be above 0".into());
    }
    let mut s = s.clone();
    s.pull = unit(s.pull);
    s.side_actions = crate::side_action::checked(&s.side_actions, s.pull)?;
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(format!("{file}: the part has no surface mesh"));
    }
    let low = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, s.pull))
        .fold(f64::MAX, f64::min);
    let parting = s.parting_at(low);
    let field = Field::compute(&mesh, s.spacing);
    let nominal = field.nominal();
    let out = crate::rotational_skin::outside_faces(brep, &mesh, &field);
    let adj = adjacency(brep);
    // The inside skin is formed by the powder, not by the mold: it is never held, and its
    // faces need no draft.
    let held: Vec<bool> = undercut::held(brep, &mesh, &field, s.pull, parting)
        .into_iter()
        .zip(&field.samples)
        .map(|(h, sm)| h && out.contains(&sm.face))
        .collect();
    let mut skip = undercut::held_faces(brep, &field, &held);
    skip.extend(brep.faces.iter().map(|f| f.id).filter(|f| !out.contains(f)));

    let mut hits: Vec<Hit> = Vec::new();
    hits.extend(undercut::check(
        &rules,
        brep,
        &mesh,
        &field,
        &held,
        s.pull,
        parting,
        (&mat_id, &mat),
        &s.side_actions,
    )?);
    let (draft_hits, steps) = draft::check(&rules, brep, &mesh, &field, &skip, &s, parting, &mat)?;
    hits.extend(draft_hits);
    hits.extend(part::corners(&rules, brep, &out, &adj)?);
    hits.extend(part::angles(&rules, brep, &out, &adj)?);
    hits.extend(size::wall(&rules, brep, &field)?);
    if let Some(t) = nominal {
        hits.extend(size::passages(&rules, brep, &field, &out, &adj, t)?);
        hits.extend(size::bosses(&rules, &bosses::find(brep), &out, t)?);
    }
    hits.extend(size::panels(&rules, brep, &out)?);
    for h in &mut hits {
        h.finding.location.file = Some(file.to_string());
    }
    hits.sort_by_key(|h| h.finding.severity);
    let marks = hits
        .iter()
        .map(|h| Mark {
            rule_id: h.finding.rule_id.clone(),
            faces: h.faces.clone(),
            at: h.at,
        })
        .collect();
    let draft_script = (!steps.is_empty()).then(|| {
        json!({
            "note": format!("Draft offered by mold check for {file} (rotational molding, pull {}, parting plane at {parting:.3} mm). Run these steps on the part's design, or add them to the part's command script.", label(s.pull)),
            "commands": steps
        })
    });
    let report = Report::new(hits.into_iter().map(|h| h.finding).collect());
    let rating = crate::score::rate(&report.findings, &crate::score::weights()?);
    Ok(Check {
        file: file.into(),
        pull: s.pull,
        pull_label: label(s.pull),
        parting,
        process: s.process.clone(),
        material: mat_id,
        nominal_wall: nominal,
        spacing: field.spacing,
        report,
        rating,
        marks,
        draft_script,
        cast: None,
        hints: Vec::new(),
        hint_marks: Vec::new(),
        hinges: Vec::new(),
    })
}
