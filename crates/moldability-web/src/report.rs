//! The JSON answer of the moldability page: the mold check (findings and marks), one card for each
//! finding and the mesh of each face for the 3D view, in the form of the machinability page, so
//! that both pages draw it with the same scripts. Provenance: our own format; the checks are the
//! mold crate's.

use crate::stl;
use machinability::brep::Brep;
use machinability::groups;
use machinability::text::with_language;
use machinability_web::abi::step_text;
use machinability_web::report::{error, faces, reader};
use machinability_web::step;
use mold::settings::{parse_pull, parse_side_actions, process_and_material};
use mold::{Settings, cards, cast, catalog, data, material, rotational, rubber};
use serde::Deserialize;
use serde_json::{Value, json};

/// Options that the page can set; every field is optional (the defaults of `mold check` apply).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    /// `injection` (default), a gravity casting process or `rotational`.
    pub process: Option<String>,
    /// A plastic for injection (default pp), a metal for casting.
    pub material: Option<String>,
    /// `+z` (default), `-x`, ... or `x,y,z`.
    pub pull: Option<String>,
    /// Height of the parting plane along the pull in mm; none: the lowest point of the part, or for
    /// injection the top of a rounded or chamfered lower edge (CamCraftLabs#971).
    pub parting: Option<f64>,
    /// Cosmetic (show) face ids, as F0,F7; empty means none.
    pub cosmetic_faces: Option<String>,
    /// Depth of a texture on every face, in mm.
    pub texture_depth: Option<f64>,
    /// The ways side actions leave the part, as `mold check --side-action` takes them: `+y`,
    /// `+y;-x` (CamCraftLabs#569).
    pub side_actions: Option<String>,
    /// The hardness of a rubber in Shore A, for the `rubber` process (CamCraftLabs#619).
    pub hardness: Option<f64>,
    /// The unit of an STL file, which names none: `mm` (default) or `inch`.
    pub stl_unit: Option<String>,
    /// An injection press of data/mold/machines/ to check the part's shot, clamp and size on
    /// (CamCraftLabs#972); none or empty: no press.
    pub machine: Option<String>,
    /// The language of the findings and the lists, a tag of [`languages`]; none or empty: English
    /// (CamCraftLabs#1107).
    pub language: Option<String>,
}

/// The languages that the page offers, as (tag, own name): English and the mold crate's catalogs.
pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    std::iter::once(("en", "English")).chain(catalog::LANGUAGES.iter().copied())
}

/// The language of the options, the tag of one of [`languages`].
fn language_of(options: &str) -> Result<&'static str, String> {
    let want = parse(options)?.language.unwrap_or_default();
    let want = if want.is_empty() { "en" } else { &want };
    let (tag, _) = languages().find(|(tag, _)| *tag == want).ok_or_else(|| {
        let tags: Vec<&str> = languages().map(|(tag, _)| tag).collect();
        format!("language '{want}': use one of {}", tags.join(", "))
    })?;
    Ok(tag)
}

/// The check settings of the options, and the millimetres for each unit of an STL file.
pub fn settings(options: &str) -> Result<(Settings, f64), String> {
    with_options(parse(options)?)
}

fn parse(options: &str) -> Result<Options, String> {
    if options.trim().is_empty() {
        return Ok(Options::default());
    }
    serde_json::from_str(options).map_err(|e| format!("options: {e}"))
}

/// The press of the options, when one is named.
pub fn machine(options: &str) -> Result<Option<String>, String> {
    Ok(parse(options)?.machine.filter(|m| !m.trim().is_empty()))
}

fn with_options(o: Options) -> Result<(Settings, f64), String> {
    let mut s = Settings::default();
    (s.process, s.material) = process_and_material(o.process.as_deref(), o.material.as_deref())?;
    if let Some(p) = o.pull {
        s.pull = parse_pull(&p)?;
    }
    if let Some(p) = o.parting {
        if !p.is_finite() {
            return Err("parting plane: give a number of mm".into());
        }
        s.parting = Some(p);
    }
    if let Some(faces) = o.cosmetic_faces.filter(|f| !f.trim().is_empty()) {
        s.cosmetic_faces =
            mold::settings::parse_faces(&faces).map_err(|e| format!("cosmetic_faces: {e}"))?;
    }
    if let Some(d) = o.texture_depth {
        if !(d.is_finite() && d > 0.0 && d <= 5.0) {
            return Err("texture depth: give a number above 0 and at most 5 mm".into());
        }
        s.texture_depth = Some(d);
    }
    if let Some(t) = o.side_actions {
        s.side_actions = parse_side_actions(&t)?;
    }
    if let Some(h) = o.hardness {
        if !rubber::is_rubber(&s.process) {
            return Err("hardness: it applies to the rubber process only".into());
        }
        s.hardness = Some(rubber::valid_hardness(h)?);
    }
    let unit = match o.stl_unit.as_deref().unwrap_or("mm") {
        "mm" => 1.0,
        "inch" => 25.4,
        u => return Err(format!("STL unit '{u}': use mm or inch")),
    };
    Ok((s, unit))
}

/// Reads a part by its file name: STL by its ending, anything else as STEP. Gives the part and the
/// millimetres for each unit of the file.
pub fn read(name: &str, file: &[u8], stl_unit: f64) -> Result<(Brep, f64), String> {
    if is_stl(name) {
        return Ok((stl::read(file, stl_unit)?, stl_unit));
    }
    let text = step_text(file);
    let unit = step::unit_scale(&text).unwrap_or(1.0);
    Ok((step::read(&text)?, unit))
}

fn is_stl(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".stl")
}

/// What a check looks for, as the titles of its rules (the list of a part with no findings).
fn checks(process: &str) -> Result<Vec<String>, String> {
    let table = mold::rules::rules()?;
    let ids: Vec<&str> = if cast::is_casting(process) {
        cast::PART_RULES.to_vec()
    } else if rotational::is_rotational(process) {
        rotational::PART_RULES.to_vec()
    } else if rubber::is_rubber(process) {
        rubber::PART_RULES.to_vec()
    } else {
        table.part_check().map(|(id, _)| id).collect()
    };
    // The page takes no thread mark, so it does not say that it checked threads.
    Ok(ids
        .iter()
        .filter(|id| **id != "MOLD-THREAD")
        .filter_map(|id| table.rules.get(*id))
        .map(|r| r.title.clone())
        .collect())
}

/// Reads and checks a part file. `name` says how it is read and is shown back. Never panics on
/// bad input.
pub fn check_json(name: &str, file: &[u8], options: &str) -> String {
    let run = || -> Result<Value, String> {
        let (s, stl_unit) = settings(options)?;
        let (brep, unit) = read(name, file, stl_unit)?;
        let (c, press) = match machine(options)? {
            Some(m) => mold::press::check(name, &brep, &s, &m).map(|(c, p)| (c, Some(p)))?,
            None => (mold::check(name, &brep, &s)?, None),
        };
        let (cards, groups, of) = cards::cards(&brep, &c);
        let (lo, hi) = brep.bbox();
        let mut check = json!(c);
        // Each mark names its group, as on the machinability page: one card for each problem.
        if let Some(marks) = check["marks"].as_array_mut() {
            for (m, g) in marks.iter_mut().zip(of) {
                m["group"] = json!(g);
            }
        }
        check["problems"] = json!(groups::summary(&groups));
        check["process"] = json!(s.process);
        check["checks"] = json!(checks(&s.process)?);
        check["bbox_size"] = json!([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]);
        if let Some(r) = &c.parting_raised {
            check["parting_note"] = json!(mold::parting::raised_note(r));
        }
        if let Some(p) = press {
            check["press"] = json!({ "line": p.line(), "notes": p.notes, "fit": p });
        }
        let mut out = json!({
            "ok": true,
            "check": check,
            "cards": cards,
            // For casting in sand or a metal mold, else null (CamCraftLabs#1406).
            "pour": mold::pour::advice(&s.process)?,
            "faces": faces(&brep),
            "reader": reader(&brep, unit),
        });
        findings::bidi::answer(&mut out, machinability::text::language());
        Ok(out)
    };
    match language_of(options).and_then(|tag| with_language(tag, run)) {
        Ok(v) => v.to_string(),
        Err(e) => error(&e),
    }
}

/// The processes of the page and the materials that each one takes:
/// `{ok, processes: [{id, name, materials: [{id, name}]}], machines: [{id, name}], languages: [{id,
/// name}]}`, from the tables of the mold crate; the machines are the injection presses
/// (CamCraftLabs#972).
pub fn choices_json() -> String {
    choices_in_json("")
}

/// [`choices_json`] with the names in the `language` of the options (CamCraftLabs#1107).
pub fn choices_in_json(options: &str) -> String {
    let run = || -> Result<Value, String> {
        let (processes, materials) = (data::processes()?, data::materials()?);
        let row = |id: &String| {
            let name = materials.rows.get(id).map_or(id, |r| &r.name);
            json!({ "id": id, "name": name })
        };
        let mut out = Vec::new();
        let all = std::iter::once("injection")
            .chain(cast::CASTING)
            .chain([rotational::PROCESS, rubber::PROCESS]);
        for id in all {
            let ids = if cast::is_casting(id) {
                cast::metals(id)?
            } else if rotational::is_rotational(id) {
                rotational::materials()?
            } else if rubber::is_rubber(id) {
                rubber::materials_of()?
            } else {
                material::ids(&materials)
            };
            let name = processes.rows.get(id).map_or(id, |r| r.name.as_str());
            out.push(json!({ "id": id, "name": name,
                             "materials": ids.iter().map(row).collect::<Vec<_>>() }));
        }
        let machines = data::machines()?;
        let presses: Vec<Value> = mold::press::machine_ids()?
            .iter()
            .map(|id| {
                let name = machines
                    .rows
                    .get(id)
                    .map_or(id.as_str(), |r| r.name.as_str());
                json!({ "id": id, "name": name })
            })
            .collect();
        let languages: Vec<Value> = languages()
            .map(|(id, name)| json!({ "id": id, "name": name }))
            .collect();
        Ok(
            json!({ "ok": true, "processes": out, "default_material": material::DEFAULT,
                   "machines": presses, "languages": languages }),
        )
    };
    match language_of(options).and_then(|tag| with_language(tag, run)) {
        Ok(v) => v.to_string(),
        Err(e) => error(&e),
    }
}
