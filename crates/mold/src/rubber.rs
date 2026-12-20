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
pub const MAKE_REFUSED: &str = "process rubber: mold make does not make a rubber mold. A rubber mold is a compression, transfer or injection mold for an elastomer, with its own cavity, flash and vent practice, so the injection, casting and silicone molds of mold make do not apply. Run mold check with --process rubber for the part rules.";

/// The open question that holds the strippable undercut of rubber.
const OPEN_UNDERCUT: &str = "OPEN-RUBBER-UNDERCUT";

pub fn is_rubber(process: &str) -> bool {
    process == PROCESS
}

/// `mold make` refuses rubber with the reason.
pub fn refuse_make(process: &str) -> Result<(), String> {
    if is_rubber(process) {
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

/// The materials that the process takes.
pub fn materials_of() -> Result<Vec<String>, String> {
    Ok(row()?.materials)
}

/// The rubber with this id, when the process takes it (case does not matter). A rubber has no
/// wall range and no strippable undercut from a source: the undercut is measured and reported
/// with no limit (OPEN-RUBBER-UNDERCUT).
pub fn material(id: &str) -> Result<(String, Material), String> {
    let ids = materials_of()?;
    let key = id.trim().to_ascii_lowercase();
    if !ids.contains(&key) {
        return Err(format!(
            "material '{id}': process {PROCESS} takes {}",
            ids.join(", ")
        ));
    }
    let table = materials()?;
    let row = table
        .rows
        .get(&key)
        .filter(|r| r.kind == "elastomer")
        .ok_or(format!(
            "material '{id}' is not an elastomer of materials.json"
        ))?;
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
        Err("hardness: give Shore A as a number above 0 and at most 100".into())
    }
}

/// A hardness given for a process that does not read it is refused, so it is not silently ignored.
pub fn refuse_hardness(s: &Settings) -> Result<(), String> {
    if s.hardness.is_some() && !is_rubber(&s.process) {
        return Err(format!(
            "hardness: it applies to the rubber process only, not to {}",
            s.process
        ));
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
                    what: format!("faces {} hold the part by {measured}", face_list(&h.faces)),
                    detail: h.finding.location.detail.clone().unwrap_or_default(),
                    measure: Some((measured, format!("no limit cited ({OPEN_UNDERCUT})"))),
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
            what: format!(
                "{h} Shore A with an undercut at faces {}",
                face_list(&faces)
            ),
            detail: format!("faces {}", face_list(&faces)),
            measure: Some((
                format!("hardness {h} Shore A"),
                format!("{lo}-{hi} Shore A for a part with an undercut"),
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
        return Err("the pull direction must not be zero".into());
    }
    if !(s.spacing.is_finite() && s.spacing > 0.0) {
        return Err("the sample spacing must be above 0".into());
    }
    if !s.side_actions.is_empty() || s.texture_depth.is_some() {
        return Err("process rubber: a side action or a texture does not apply (the rubber stretches off the core, and the guide gives no texture rule)".into());
    }
    let shore = s.hardness.map(valid_hardness).transpose()?;
    let mut s = s.clone();
    s.pull = unit(s.pull);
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
    })
}
