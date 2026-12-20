//! The part check for gravity casting (CamCraftLabs#235): a part in a metal, along the pull with
//! a flat parting plane, checked by the CAST-* rules that its process row of
//! data/mold/processes.json lists (draft by length of draw, cored holes, wall, fillets, thick
//! sections that need a feeder) plus the notes on shrinkage, machining stock, coating and the
//! dry, preheated mold with the metal's pour temperature. A value that no source gives (the
//! Zamak pour temperature and preheat, OPEN-ZAMAK-GRAVITY) is reported as not known.
//! Provenance: our own code; the limits and their sources are in data/mold/, from
//! docs/decisions/226-mold-research.md section 2.3 and docs/decisions/235-mold-casting.md.

use crate::cast_part;
use crate::check::{Check, Mark};
use crate::data::{Row, materials, processes};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::rules::rules;
use crate::sample::Field;
use crate::settings::{Settings, label};
use crate::{corners, undercut, walls};
use findings::{Report, Severity};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, unit};
use serde::Serialize;
use serde_json::json;

/// The casting processes that the part check runs.
pub const CASTING: [&str; 4] = [
    "gravity-permanent",
    "zamak-gravity",
    "gravity-sand",
    "gravity-plaster",
];

/// The casting processes that `mold make` builds a mold for (sand and plaster are reference
/// rows of the research: their molds are rammed or poured round a pattern, not cut).
pub const MAKE: [&str; 2] = ["gravity-permanent", "zamak-gravity"];

/// The CAST-* rules of the part check; the feed and melt rules run on the mold (`cast_findings`).
pub const PART_RULES: [&str; 11] = [
    "CAST-DRAFT",
    "CAST-DRAFT-SAND",
    "CAST-CORED-HOLE",
    "CAST-WALL",
    "CAST-FILLET",
    "CAST-RISER",
    "CAST-JUNCTION",
    "CAST-SHRINK",
    "CAST-MACHINING",
    "CAST-DRY",
    "CAST-COAT",
];

pub fn is_casting(process: &str) -> bool {
    CASTING.contains(&process)
}

/// A point where a feeder (riser) stands on the part: on a face that looks up the pull with
/// nothing of the part above it, at the thickest section of the place it feeds.
#[derive(Debug, Clone, Serialize)]
pub struct Feeder {
    pub at: V,
    /// The section there, in mm.
    pub section: f64,
    /// The faces of the thick section that it feeds (empty: the heaviest place of a part with
    /// no thick section).
    pub faces: Vec<usize>,
}

/// What the casting check measured, for `mold make`.
#[derive(Debug, Clone, Serialize)]
pub struct CastFacts {
    pub process: String,
    /// The thinnest face wall in mm (the median of a face's wall measures).
    pub thinnest_wall: Option<f64>,
    /// The casting modulus: volume over surface area, in mm.
    pub modulus_mm: f64,
    pub feeders: Vec<Feeder>,
    /// Thick sections with no face that a feeder can stand on.
    pub unfed: Vec<Vec<usize>>,
}

/// The metals that a casting process takes.
pub fn metals(process: &str) -> Result<Vec<String>, String> {
    let p = processes()?;
    let row = p
        .rows
        .get(process)
        .filter(|_| is_casting(process))
        .ok_or(format!(
            "process '{process}': use injection or one of {}",
            CASTING.join(", ")
        ))?;
    Ok(row.materials.clone())
}

/// The metal with this id for the process (case does not matter). Nothing strips off a metal
/// casting, so its strippable undercut is 0 %; its wall limits are read by the CAST-WALL check.
pub fn metal(process: &str, id: &str) -> Result<(String, Material), String> {
    let ids = metals(process)?;
    let key = id.trim().to_ascii_lowercase();
    if !ids.contains(&key) {
        return Err(format!(
            "material '{id}': process {process} takes {}",
            ids.join(", ")
        ));
    }
    let m = materials()?;
    let row = m
        .rows
        .get(&key)
        .filter(|r| r.kind == "metal")
        .ok_or(format!("material '{id}' is not a metal of materials.json"))?;
    Ok((
        key,
        Material {
            family: None,
            name: row.name.clone(),
            wall_mm: Some([0.0, 0.0]),
            wall_open: None,
            strip_pct: Some(0.0),
            strip_open: None,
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

/// The process row of a casting process.
pub fn process_row(process: &str) -> Result<Row, String> {
    let mut p = processes()?;
    p.rows
        .remove(process)
        .filter(|_| is_casting(process))
        .ok_or(format!("process '{process}' is not a casting process"))
}

pub fn check(file: &str, brep: &Brep, s: &Settings) -> Result<Check, String> {
    let rules = rules()?;
    let prow = process_row(&s.process)?;
    let (mat_id, mat) = metal(&s.process, &s.material)?;
    let mats = materials()?;
    let mrow = mats
        .rows
        .get(&mat_id)
        .ok_or(format!("no material {mat_id}"))?;
    if len(s.pull) < 1e-9 || s.pull.iter().any(|x| !x.is_finite()) {
        return Err("the pull direction must not be zero".into());
    }
    if !(s.spacing.is_finite() && s.spacing > 0.0) {
        return Err("the sample spacing must be above 0".into());
    }
    let on = |r: &str| prow.rules.iter().any(|x| x == r);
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
    let held = undercut::held(brep, &mesh, &field, s.pull, parting);
    let held_faces = undercut::held_faces(brep, &field, &held);

    let mut hits: Vec<Hit> = Vec::new();
    if on("MOLD-UNDERCUT") {
        let m = (mat_id.as_str(), &mat);
        hits.extend(undercut::check(
            &rules,
            brep,
            &mesh,
            &field,
            &held,
            s.pull,
            parting,
            m,
            &s.side_actions,
        )?);
    }
    let holes: Vec<_> = machinability::cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    let mut skip = held_faces.clone();
    if on("CAST-CORED-HOLE") {
        skip.extend(holes.iter().flat_map(|g| g.faces.iter().copied()));
        hits.extend(cast_part::cored_holes(&rules, &field, &holes, &s, parting)?);
    }
    if on("MOLD-CORE-PIN") {
        hits.extend(crate::checks::core_pins::check(
            &rules, brep, &holes, s.pull,
        )?);
    }
    let sand = on("CAST-DRAFT-SAND");
    let (draft_hits, steps) = if on("CAST-DRAFT") || sand {
        cast_part::draft(&rules, brep, &mesh, &field, &skip, &s, parting, sand)?
    } else {
        (Vec::new(), Vec::new())
    };
    hits.extend(draft_hits);
    if on("CAST-FILLET") {
        let r = rules.limit("CAST-FILLET", "radius_min_in")? * crate::fit::MM_PER_IN;
        hits.extend(corners::check_limit(&rules, brep, "CAST-FILLET", r, &[]));
    } else if on("MOLD-CORNER") {
        hits.extend(corners::check(&rules, brep, nominal, &[])?);
    }
    let thinnest = brep
        .faces
        .iter()
        .filter_map(|f| walls::face_wall(&field, f.id))
        .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.min(t))));
    if on("CAST-WALL") {
        hits.extend(cast_part::wall(
            &rules, brep, &field, &s.process, mrow, thinnest,
        ));
    }
    let mut feeders = Vec::new();
    let mut unfed = Vec::new();
    if let Some(t) = nominal {
        if on("MOLD-WALL-UNIFORM") {
            hits.extend(walls::uniform(&rules, &field, t)?);
        }
        let thick = walls::thick(&rules, brep, &field, t)?;
        if on("CAST-RISER") {
            for h in thick {
                match top_point(&mesh, &field, &h.faces, s.pull) {
                    Some((at, section)) => {
                        hits.push(riser_note(&rules, &h, section));
                        feeders.push(Feeder {
                            at,
                            section,
                            faces: h.faces,
                        });
                    }
                    None => {
                        hits.push(unfed_hit(&rules, &h));
                        unfed.push(h.faces);
                    }
                }
            }
        } else if on("MOLD-THICK") {
            hits.extend(thick);
        }
        if on("CAST-JUNCTION") {
            let found = crate::cast_junction::check(&rules, brep, &mesh, t, &feeders, s.pull)?;
            hits.extend(found);
        }
    }
    if feeders.is_empty() {
        let all: Vec<usize> = brep.faces.iter().map(|f| f.id).collect();
        if let Some((at, section)) = top_point(&mesh, &field, &all, s.pull) {
            feeders.push(Feeder {
                at,
                section,
                faces: Vec::new(),
            });
        }
    }
    let area: f64 = brep.faces.iter().map(|f| f.area).sum();
    let modulus_mm = if area > 0.0 { brep.volume / area } else { 0.0 };
    hits.extend(cast_part::notes(
        &rules,
        brep,
        &s.process,
        &prow,
        (&mat_id, mrow),
    )?);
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
            "note": format!("Draft offered by mold check for {file} (casting by {}, pull {}, parting plane at {parting:.3} mm). Run these steps on the part's design, or add them to the part's command script.", s.process, label(s.pull)),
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
        hints: Vec::new(),
        hint_marks: Vec::new(),
        hinges: Vec::new(),
        cast: Some(CastFacts {
            process: s.process.clone(),
            thinnest_wall: thinnest,
            modulus_mm,
            feeders,
            unfed,
        }),
    })
}

/// The thickest place among `faces` that looks up the pull (within about 8 degrees) with
/// nothing of the part above it: where an open feeder can stand.
fn top_point(mesh: &Mesh, field: &Field, faces: &[usize], pull: V) -> Option<(V, f64)> {
    let mut best: Option<(V, f64)> = None;
    for (i, sm) in field.samples.iter().enumerate() {
        if !faces.contains(&sm.face) || dot(sm.n, pull) < 0.99 {
            continue;
        }
        if mesh.blocked(add(sm.p, scale(sm.n, 1e-3)), pull) {
            continue;
        }
        let sec = field.section(i);
        if best.is_none_or(|(_, b)| sec > b + 1e-9) {
            best = Some((sm.p, sec));
        }
    }
    best
}

fn riser_note(rules: &crate::rules::Rules, h: &Hit, section: f64) -> Hit {
    hit(
        rules,
        HitSpec {
            rule: "CAST-RISER",
            severity: Some(Severity::Note),
            what: format!(
                "the thick section at faces {} ({section:.2} mm across) freezes last and needs a feeder; mold make stands an open riser on it",
                face_list(&h.faces)
            ),
            detail: format!("faces {} near {}", face_list(&h.faces), p3(h.at)),
            measure: h
                .finding
                .why
                .measured
                .clone()
                .zip(h.finding.why.limit.clone()),
            extra: String::new(),
            first_fix: None,
            faces: h.faces.clone(),
            at: h.at,
        },
    )
}

fn unfed_hit(rules: &crate::rules::Rules, h: &Hit) -> Hit {
    hit(
        rules,
        HitSpec {
            rule: "CAST-RISER",
            severity: None,
            what: format!(
                "the thick section at faces {} has no face that looks up the pull free of the part, so no open riser can stand on it",
                face_list(&h.faces)
            ),
            detail: format!("faces {} near {}", face_list(&h.faces), p3(h.at)),
            measure: h
                .finding
                .why
                .measured
                .clone()
                .zip(h.finding.why.limit.clone()),
            extra: "Feed it with a side or blind feeder placed by hand, or core the section out."
                .into(),
            first_fix: None,
            faces: h.faces.clone(),
            at: h.at,
        },
    )
}
