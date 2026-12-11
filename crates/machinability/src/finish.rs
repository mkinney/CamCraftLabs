//! The required surface finish (CamCraftLabs#292): the Ra setting, what each Ra choice means in
//! plain words, and MACH-FINISH, the extra work a finer finish than the standard milled one needs
//! (a finishing pass and wipers, slower feeds and more passes, or a second process that fits the
//! material and the kind of face).
//! Provenance: the bands, the plain-word meanings and the processes with their sources are in
//! data/machinability/finish.json (books with their printed pages); the code is our own.

use crate::brep::Brep;
use crate::geom::V;
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use findings::Severity;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const FINISH_JSON: &str = include_str!("../../../data/machinability/finish.json");

/// The standard machined finish, Ra 3.2 µm (125 µin): the default of the setting.
pub const STANDARD_UM: f64 = 3.2;
/// One microinch in micrometres.
const UM_PER_UIN: f64 = 0.0254;
/// The range an Ra setting may take, in µm.
const LOWEST_UM: f64 = 0.01;
const HIGHEST_UM: f64 = 50.0;
/// A value within this share of a choice is that choice (63 µin is 1.6002 µm, not finer than 1.6).
const SAME: f64 = 0.03;

/// One Ra choice: its value in µm and µin, what the surface is like, and where it is used.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grade {
    pub ra_um: f64,
    pub ra_uin: f64,
    pub like: String,
    #[serde(rename = "use")]
    pub use_: String,
}

/// The extra work of the finishes finer than `below_um` (and not finer than the next band).
#[derive(Debug, Clone, Deserialize)]
pub struct Band {
    pub below_um: f64,
    pub severity: Severity,
    pub work: String,
    /// When true, milling alone does not reach it: the finding names the second processes.
    #[serde(default)]
    pub second_process: bool,
    pub source: String,
}

/// A second process after milling: the face kinds (`bore`, `flat`, `3d`) it fits, and the
/// finest Ra in µm that it reaches in normal practice in each material it fits, keyed by a
/// material id of materials.json or, for the rest, by the material's group (`P`, `M`, `K`, `N`,
/// `S`, `plastic` ...). A material in neither is left out, with the reason `not_for_by` gives for
/// its id or group, else `not_for`.
#[derive(Debug, Clone, Deserialize)]
pub struct Process {
    pub name: String,
    pub kinds: Vec<String>,
    pub reaches: BTreeMap<String, f64>,
    pub does: String,
    pub not_for: String,
    /// A reason that holds only for some materials, by material id or group.
    #[serde(default)]
    pub not_for_by: BTreeMap<String, String>,
    pub source: String,
}

impl Process {
    /// The finest Ra (µm) this process reaches in a material, if it fits the material.
    pub fn best(&self, id: &str, group: &str) -> Option<f64> {
        self.reaches
            .get(id)
            .or_else(|| self.reaches.get(group))
            .copied()
    }

    /// Why this process is left out for a material that it does not fit.
    pub fn why_not(&self, id: &str, group: &str) -> &str {
        self.not_for_by
            .get(id)
            .or_else(|| self.not_for_by.get(group))
            .unwrap_or(&self.not_for)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    /// Ra in one line, and that a callout is a maximum.
    pub ra: String,
    pub ra_source: String,
    pub grades: Vec<Grade>,
    pub grades_source: String,
    pub bands: Vec<Band>,
    pub processes: Vec<Process>,
}

pub fn table() -> Result<Table, String> {
    serde_json::from_str(FINISH_JSON).map_err(|e| format!("machinability finish.json: {e}"))
}

/// The Ra choices of the setting, from the roughest to the finest.
pub fn grades() -> Result<Vec<Grade>, String> {
    Ok(table()?.grades)
}

fn number(t: &str, what: &str) -> Result<f64, String> {
    t.trim()
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite() && *x > 0.0)
        .ok_or(format!(
            "finish '{what}': give \"standard\", an Ra in micrometres such as 1.6, or 63uin"
        ))
}

/// Reads a finish setting: `standard` (Ra 3.2 µm), an Ra in micrometres (`1.6`, `1.6um`,
/// `Ra 1.6 µm`) or in microinches (`63uin`, `63 µin`). Gives Ra in µm.
pub fn parse(text: &str) -> Result<f64, String> {
    let t = text.trim().to_lowercase().replace(['μ', 'µ'], "u");
    let t = t.strip_prefix("ra").unwrap_or(&t).trim();
    if t.is_empty() || t == "standard" || t == "default" {
        return Ok(STANDARD_UM);
    }
    let um = if let Some(x) = t
        .strip_suffix("microinches")
        .or_else(|| t.strip_suffix("microinch"))
        .or_else(|| t.strip_suffix("uin"))
    {
        number(x, text)? * UM_PER_UIN
    } else {
        let x = t
            .strip_suffix("microns")
            .or_else(|| t.strip_suffix("micron"))
            .or_else(|| t.strip_suffix("um"))
            .unwrap_or(t);
        let x = number(x, text)?;
        if x > HIGHEST_UM && !t.ends_with('m') && !t.ends_with('n') {
            return Err(format!(
                "finish '{text}': Ra {x} um is rougher than any milled face; for microinches write {x}uin"
            ));
        }
        x
    };
    if !(LOWEST_UM..=HIGHEST_UM).contains(&um) {
        return Err(format!(
            "finish '{text}': give an Ra from {LOWEST_UM} to {HIGHEST_UM} um (0.4 to 2000 uin)"
        ));
    }
    Ok(um)
}

/// The choice that `ra_um` is (within 3 %), if any.
pub fn grade_of(grades: &[Grade], ra_um: f64) -> Option<&Grade> {
    grades
        .iter()
        .find(|g| (g.ra_um - ra_um).abs() <= SAME * g.ra_um)
}

/// `Ra 1.6 µm (63 µin)`; a value that is no choice shows its own µin.
pub fn label(grades: &[Grade], ra_um: f64) -> String {
    match grade_of(grades, ra_um) {
        Some(g) => format!("Ra {} µm ({} µin)", g.ra_um, g.ra_uin),
        None => format!(
            "Ra {} µm ({:.0} µin)",
            (ra_um * 1000.0).round() / 1000.0,
            ra_um / UM_PER_UIN
        ),
    }
}

/// The band of a finish: the finest band whose limit it is finer than; none for the standard
/// finish or a rougher one.
pub fn band(t: &Table, ra_um: f64) -> Option<&Band> {
    t.bands
        .iter()
        .filter(|b| ra_um < b.below_um * (1.0 - SAME))
        .min_by(|a, b| a.below_um.total_cmp(&b.below_um))
}

/// The help of `--finish`: Ra in one line, then each choice with what it means.
pub fn help() -> Result<String, String> {
    let t = table()?;
    let mut out = format!(
        "Required finish (--finish), Ra. {} ({})\n",
        t.ra, t.ra_source
    );
    for g in &t.grades {
        let default = if (g.ra_um - STANDARD_UM).abs() < 1e-9 {
            ", standard (the default)"
        } else {
            ""
        };
        out.push_str(&format!(
            "  {} µm ({} µin){default}: {}. Typical use: {}.\n",
            g.ra_um, g.ra_uin, g.like, g.use_
        ));
    }
    out.push_str(&format!("Source of the descriptions: {}", t.grades_source));
    Ok(out)
}

/// The description of the MCP input `finish`, with each choice in plain words.
pub fn mcp_description() -> String {
    let Ok(t) = table() else {
        return "Required surface finish Ra: \"standard\" (Ra 3.2 µm) or an Ra in µm".into();
    };
    let choices: Vec<String> = t
        .grades
        .iter()
        .map(|g| format!("{} µm ({} µin): {}", g.ra_um, g.ra_uin, g.like))
        .collect();
    format!(
        "Required surface finish of the whole part, Ra (a STEP file carries no finish callouts): \"standard\" (the default, Ra 3.2 µm / 125 µin), a number in µm such as 1.6, or a string such as \"63uin\". {} Choices: {}.",
        t.ra,
        choices.join("; ")
    )
}

/// The kinds of face a second process is chosen by: `bore` (a full round hole), `flat` (a
/// plane) and `3d` (any other face: outside rounds, fillets, freeform).
pub fn face_kinds(brep: &Brep) -> Vec<(&'static str, Vec<usize>)> {
    let bores: Vec<usize> = crate::cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole())
        .flat_map(|g| g.faces.clone())
        .collect();
    let mut flat = Vec::new();
    let mut shaped = Vec::new();
    for (i, f) in brep.faces.iter().enumerate() {
        if bores.contains(&i) {
            continue;
        }
        if f.kind == "plane" {
            flat.push(i);
        } else {
            shaped.push(i);
        }
    }
    [("bore", bores), ("flat", flat), ("3d", shaped)]
        .into_iter()
        .filter(|(_, faces)| !faces.is_empty())
        .collect()
}

/// `1 bore`, `7 flat faces`: the place of a finding.
fn kind_count(kind: &str, n: usize) -> String {
    let one = match kind {
        "bore" => "bore",
        "flat" => "flat face",
        _ => "3D face",
    };
    if n == 1 {
        format!("1 {one}")
    } else if kind == "bore" {
        format!("{n} bores")
    } else {
        format!("{n} {one}s")
    }
}

/// The words of a face kind in a finding.
fn kind_words(kind: &str) -> &'static str {
    match kind {
        "bore" => "bores",
        "flat" => "flat faces",
        _ => "3D faces (outside rounds, fillets, freeform)",
    }
}

/// The second processes for a face kind in a material (`id`, `group`) at a finish: those that
/// fit and reach it, and the others for that kind with the reason each is left out.
pub fn processes_for<'a>(
    t: &'a Table,
    kind: &str,
    id: &str,
    group: &str,
    ra_um: f64,
) -> (Vec<&'a Process>, Vec<String>) {
    let (mut fit, mut out) = (Vec::new(), Vec::new());
    for p in t
        .processes
        .iter()
        .filter(|p| p.kinds.iter().any(|k| k == kind))
    {
        match p.best(id, group) {
            Some(best) if ra_um >= best * (1.0 - SAME) => fit.push(p),
            Some(best) => out.push(format!(
                "{} reaches only about Ra {best} µm ({:.0} µin) in this material ({})",
                p.name,
                best / UM_PER_UIN,
                p.source
            )),
            None => out.push(format!("{}: {}", p.name, p.why_not(id, group))),
        }
    }
    (fit, out)
}

/// The MACH-FINISH findings of a part: none for the standard finish or a rougher one; one for
/// the whole part when milling reaches it with more care; else one for each kind of face, with
/// the second processes that fit that kind in this material (`id`, an id of materials.json).
pub fn check(
    rules: &Rules,
    brep: &Brep,
    ra_um: f64,
    (id, m): (&str, &Material),
    at: V,
) -> Result<Vec<Hit>, String> {
    let t = table()?;
    let Some(b) = band(&t, ra_um) else {
        return Ok(Vec::new());
    };
    let label = label(&t.grades, ra_um);
    let meaning = grade_of(&t.grades, ra_um)
        .map(|g| format!(" ({}; typical use: {})", g.like, g.use_))
        .unwrap_or_default();
    let measure = Some((
        label.clone(),
        format!("Ra {STANDARD_UM} µm (125 µin) or rougher for the standard milled finish"),
    ));
    let spec = |what: String, detail: String, extra: String, faces: Vec<usize>, at: V| HitSpec {
        rule: "MACH-FINISH",
        severity: Some(b.severity),
        what,
        detail,
        measure: measure.clone(),
        extra,
        faces,
        at,
    };
    let head = format!(
        "The required finish is {label}{meaning}. {} ({})",
        b.work, b.source
    );
    if !b.second_process {
        return Ok(vec![hit(
            rules,
            spec(
                format!("{label} needs more than the standard milled finish"),
                "whole part (the required finish setting)".into(),
                head,
                Vec::new(),
                at,
            ),
        )]);
    }
    let mut out = Vec::new();
    for (kind, faces) in face_kinds(brep) {
        let (fit, left_out) = processes_for(&t, kind, id, &m.group, ra_um);
        let words = kind_words(kind);
        let mut how = if fit.is_empty() {
            format!(
                " No second process of the table fits {words} in {} at this finish: relax the finish on them where the function allows, or ask a finishing shop.",
                m.name
            )
        } else {
            let list: Vec<String> = fit
                .iter()
                .map(|p| format!("{}: {} ({})", p.name, p.does, p.source))
                .collect();
            format!(" For {words} in {}: {}.", m.name, list.join("; "))
        };
        if !left_out.is_empty() {
            how.push_str(&format!(" Left out: {}.", left_out.join("; ")));
        }
        let names: Vec<&str> = fit.iter().map(|p| p.name.as_str()).collect();
        let what = if names.is_empty() {
            format!("{label} on {words}: no listed second process fits this material")
        } else {
            format!(
                "{label} on {words}: needs {} after milling",
                names.join(" or ")
            )
        };
        let at = faces
            .first()
            .and_then(|&i| brep.faces.get(i))
            .map(|f| brep.centre(f))
            .unwrap_or(at);
        out.push(hit(
            rules,
            spec(
                what,
                format!(
                    "{} (the required finish setting)",
                    kind_count(kind, faces.len())
                ),
                format!("{head}{how}"),
                faces,
                at,
            ),
        ));
    }
    Ok(out)
}
