//! The part check for molded rubber (CamCraftLabs#619): a seal, grommet or lip seal in a generic
//! elastomer of a given hardness (Shore A), along the pull with a flat parting plane. Soft rubber
//! stretches off the core, so an undercut is a cost with its measured per cent and no limit
//! (RUBBER-UNDERCUT, OPEN-RUBBER-UNDERCUT), not a failure; the checks are the knife edge, the hole
//! depth and diameter, the corner radius seen along the pull, a rounded edge on the parting line,
//! and a note for a hardness outside 30-80 Shore A when the part has an undercut. No rib, boss,
//! gate or wall rule applies: the guide does not support them for rubber. `mold make` refuses the
//! process.
//! Provenance: our own code; the limits and their source (Minnesota Rubber and Plastics,
//! Elastomers and Thermoplastics Engineering Design Guide, 2011) are in data/mold/ and
//! docs/decisions/619-rubber-molding.md.

use crate::catalog::{t, tr};
use crate::check::{Check, Mark};
use crate::data::{Row, materials, processes};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::material::Material;
use crate::rubber_knife as knife;
use crate::rubber_part as part;
use crate::rules::{Rules, rules};
use crate::sample::Field;
use crate::settings::{Settings, label};
use crate::undercut;
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{Mesh, dot, len, unit};

/// The process id of data/mold/processes.json.
pub const PROCESS: &str = "rubber";

/// The material when none is given: the one generic rubber of the process row.
pub const DEFAULT_MATERIAL: &str = "rubber";

/// The rules of the rubber part check.
pub const PART_RULES: [&str; 6] = [
    "RUBBER-UNDERCUT",
    "RUBBER-KNIFE-EDGE",
    "RUBBER-HOLE",
    "RUBBER-CORNER",
    "RUBBER-PARTING-EDGE",
    "RUBBER-HARDNESS",
];

/// Why `mold make` makes no mold for this process.
pub fn make_refused() -> &'static str {
    t("rubber.make_refused")
}

/// The open question that holds the strippable undercut of rubber.
const OPEN_UNDERCUT: &str = "OPEN-RUBBER-UNDERCUT";

pub fn is_rubber(process: &str) -> bool {
    process == PROCESS
}

/// `mold make` refuses rubber with the reason.
pub fn refuse_make(process: &str) -> Result<(), String> {
    if is_rubber(process) {
        return Err(make_refused().into());
    }
    Ok(())
}

/// The process row.
pub fn row() -> Result<Row, String> {
    processes()?
        .rows
        .remove(PROCESS)
        .ok_or_else(|| tr!("rubber.no_row", process = PROCESS))
}

/// The materials that the process takes.
pub fn materials_of() -> Result<Vec<String>, String> {
    Ok(row()?.materials)
}

/// The rubber with this id or name, when the process takes it. A rubber has no
/// wall range and no strippable undercut from a source: the undercut is measured and reported
/// with no limit (OPEN-RUBBER-UNDERCUT).
pub fn material(id: &str) -> Result<(String, Material), String> {
    let ids = materials_of()?;
    let table = materials()?;
    let key = crate::data::id_in(&table, id);
    if !ids.contains(&key) {
        return Err(tr!(
            "rubber.takes",
            id = id,
            process = PROCESS,
            list = ids.join(", ")
        ));
    }
    let row = table
        .rows
        .get(&key)
        .filter(|r| r.kind == "elastomer")
        .ok_or_else(|| tr!("rubber.not_elastomer", id = id))?;
    Ok((
        key,
        Material {
            name: row.name.clone(),
            family: None,
            wall_mm: None,
            wall_open: Some(OPEN_UNDERCUT.into()),
            strip_pct: None,
            strip_open: Some(OPEN_UNDERCUT.into()),
            draft_min: None,
            bend: None,
            rib_minimal: None,
            rib_slight: None,
            glass_filled: false,
            glass: None,
            shrink_flow: None,
            shrink_cross: None,
        },
    ))
}

/// The hardness in Shore A, or an error when it is not a number from 1 to 100.
pub fn valid_hardness(h: f64) -> Result<f64, String> {
    if h.is_finite() && h > 0.0 && h <= 100.0 {
        Ok(h)
    } else {
        Err(t("rubber.hardness.invalid").into())
    }
}

/// A hardness given for a process that does not read it is refused, so it is not silently ignored.
pub fn refuse_hardness(s: &Settings) -> Result<(), String> {
    if s.hardness.is_some() && !is_rubber(&s.process) {
        return Err(tr!("rubber.hardness.process", process = s.process));
    }
    Ok(())
}

/// The undercuts of the generic rubber as RUBBER-UNDERCUT: each held group of faces from the
/// undercut measure, with its measured per cent and no limit.
fn undercuts(rules: &Rules, hits: Vec<Hit>) -> Vec<Hit> {
    hits.into_iter()
        .map(|h| {
            let measured = h.finding.why.measured.clone().unwrap_or_default();
            hit(
                rules,
                HitSpec {
                    rule: "RUBBER-UNDERCUT",
                    severity: None,
                    what: tr!(
                        "rubber.undercut.what",
                        faces = face_list(&h.faces),
                        measured = measured
                    ),
                    detail: h.finding.location.detail.clone().unwrap_or_default(),
                    measure: Some((measured, tr!("rubber.undercut.limit", open = OPEN_UNDERCUT))),
                    extra: String::new(),
                    first_fix: None,
                    faces: h.faces,
                    at: h.at,
                },
            )
        })
        .collect()
}

/// RUBBER-HARDNESS: a note when the hardness is outside the easy range and the part has an
/// undercut (`under` are its RUBBER-UNDERCUT hits).
fn hardness(rules: &Rules, shore: Option<f64>, under: &[Hit]) -> Result<Option<Hit>, String> {
    let (lo, hi) = (
        rules.limit("RUBBER-HARDNESS", "shore_min")?,
        rules.limit("RUBBER-HARDNESS", "shore_max")?,
    );
    let Some(h) = shore.filter(|h| (*h < lo || *h > hi) && !under.is_empty()) else {
        return Ok(None);
    };
    let mut faces: Vec<usize> = under.iter().flat_map(|u| u.faces.clone()).collect();
    faces.sort_unstable();
    faces.dedup();
    let at = under.first().map_or([0.0; 3], |u| u.at);
    Ok(Some(hit(
        rules,
        HitSpec {
            rule: "RUBBER-HARDNESS",
            severity: None,
            what: tr!("rubber.hardness.what", h = h, faces = face_list(&faces)),
            detail: tr!("rubber.hardness.place", faces = face_list(&faces)),
            measure: Some((
                tr!("rubber.hardness.measure", h = h),
                tr!("rubber.hardness.limit", lo = lo, hi = hi),
            )),
            extra: String::new(),
            first_fix: None,
            faces,
            at,
        },
    )))
}

pub fn check(file: &str, brep: &Brep, s: &Settings) -> Result<Check, String> {
    let rules = rules()?;
    let (mat_id, mat) = material(&s.material)?;
    if len(s.pull) < 1e-9 || s.pull.iter().any(|x| !x.is_finite()) {
        return Err(t("check.no_pull").into());
    }
    if !(s.spacing.is_finite() && s.spacing > 0.0) {
        return Err(t("check.no_spacing").into());
    }
    if !s.side_actions.is_empty() || s.texture_depth.is_some() {
        return Err(t("rubber.no_options").into());
    }
    let shore = s.hardness.map(valid_hardness).transpose()?;
    let mut s = s.clone();
    s.pull = unit(s.pull);
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(tr!("check.no_mesh", file = file));
    }
    let low = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, s.pull))
        .fold(f64::MAX, f64::min);
    let parting = s.parting_at(low);
    let field = Field::compute(&mesh, s.spacing);
    let held = undercut::held(brep, &mesh, &field, s.pull, parting);

    let under = undercuts(
        &rules,
        undercut::check(
            &rules,
            brep,
            &mesh,
            &field,
            &held,
            s.pull,
            parting,
            (&mat_id, &mat),
            &[],
        )?,
    );
    let flat_min = rules.limit("RUBBER-KNIFE-EDGE", "flat_min_mm")?;
    let wedge_max = rules.limit("RUBBER-KNIFE-EDGE", "wedge_max_deg")?;
    let knives = knife::find(brep, flat_min, wedge_max);
    let used: Vec<usize> = knives.iter().flat_map(|k| k.edges.clone()).collect();
    let holes: Vec<_> = machinability::cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    let mut hits: Vec<Hit> = Vec::new();
    hits.extend(hardness(&rules, shore, &under)?);
    hits.extend(under);
    hits.extend(knife::check(&rules, &knives)?);
    hits.extend(part::holes(&rules, &holes)?);
    hits.extend(part::corners(&rules, brep, s.pull, &used)?);
    hits.extend(part::parting_edges(&rules, brep, s.pull, parting));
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
    let report = Report::new(hits.into_iter().map(|h| h.finding).collect());
    let rating = crate::score::rate(&report.findings, &crate::score::weights()?);
    Ok(Check {
        file: file.into(),
        pull: s.pull,
        pull_label: label(s.pull),
        parting,
        parting_raised: None,
        core_faces: Vec::new(),
        process: s.process.clone(),
        material: mat_id,
        nominal_wall: None,
        spacing: field.spacing,
        report,
        rating,
        marks,
        draft_script: None,
        cast: None,
        hints: Vec::new(),
        hint_marks: Vec::new(),
        hinges: Vec::new(),
        silicone: None,
    })
}
