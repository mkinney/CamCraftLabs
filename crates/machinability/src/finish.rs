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
use crate::text::{f0, one_or, sentences, tr};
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
/// `S`, `plastic` ...). A material in neither has `not_for` as the reason.
#[derive(Debug, Clone, Deserialize)]
pub struct Process {
    pub name: String,
    pub kinds: Vec<String>,
    pub reaches: BTreeMap<String, f64>,
    pub does: String,
    pub not_for: String,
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
    crate::data_texts::parse(&crate::data_texts::FINISH, "", FINISH_JSON)
        .map_err(|e| tr!("data.finish", error = e))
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
        .ok_or_else(|| tr!("finish.parse", text = what))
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
            return Err(tr!("finish.too_rough", text = text, x = x));
        }
        x
    };
    if !(LOWEST_UM..=HIGHEST_UM).contains(&um) {
        return Err(tr!(
            "finish.range",
            text = text,
            low = LOWEST_UM,
            high = HIGHEST_UM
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
        Some(g) => tr!("finish.label", um = g.ra_um, uin = g.ra_uin),
        None => tr!(
            "finish.label",
            um = (ra_um * 1000.0).round() / 1000.0,
            uin = f0(ra_um / UM_PER_UIN)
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
    let mut lines = vec![tr!("finish.help.head", ra = t.ra, source = t.ra_source)];
    for g in &t.grades {
        let id = if (g.ra_um - STANDARD_UM).abs() < 1e-9 {
            "finish.help.standard"
        } else {
            "finish.help.grade"
        };
        let line = tr!(
            id,
            um = g.ra_um,
            uin = g.ra_uin,
            like = g.like,
            used = g.use_
        );
        lines.push(format!("  {line}"));
    }
    lines.push(tr!("finish.help.source", source = t.grades_source));
    Ok(lines.join("\n"))
}

/// The description of the MCP input `finish`, with each choice in plain words.
pub fn mcp_description() -> String {
    let Ok(t) = table() else {
        return tr!("finish.mcp.short");
    };
    let choices: Vec<String> = t
        .grades
        .iter()
        .map(|g| {
            tr!(
                "finish.mcp.choice",
                um = g.ra_um,
                uin = g.ra_uin,
                like = g.like
            )
        })
        .collect();
    tr!("finish.mcp.full", ra = t.ra, choices = choices.join("; "))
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
    let id = match kind {
        "bore" => one_or(n, "finish.bores.one", "finish.bores.other"),
        "flat" => one_or(n, "finish.flats.one", "finish.flats.other"),
        _ => one_or(n, "finish.shaped.one", "finish.shaped.other"),
    };
    tr!(id, n = n)
}

/// The words of a face kind in a finding.
fn kind_words(kind: &str) -> String {
    tr!(match kind {
        "bore" => "finish.kind.bore",
        "flat" => "finish.kind.flat",
        _ => "finish.kind.shaped",
    })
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
            Some(best) => out.push(tr!(
                "finish.out_of_reach",
                process = p.name,
                um = best,
                uin = f0(best / UM_PER_UIN),
                source = p.source
            )),
            None => out.push(format!("{}: {}", p.name, p.not_for)),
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
    let required = match grade_of(&t.grades, ra_um) {
        Some(g) => tr!(
            "finish.required.known",
            label = label,
            like = g.like,
            used = g.use_
        ),
        None => tr!("finish.required.other", label = label),
    };
    let measure = Some((label.clone(), tr!("finish.limit", um = STANDARD_UM)));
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
    let head = format!("{required} {} ({})", b.work, b.source);
    if !b.second_process {
        return Ok(vec![hit(
            rules,
            spec(
                tr!("finish.care.what", label = label),
                tr!("finish.care.at"),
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
        let how = if fit.is_empty() {
            tr!("finish.none.why", faces = words, material = m.name)
        } else {
            let list: Vec<String> = fit
                .iter()
                .map(|p| format!("{}: {} ({})", p.name, p.does, p.source))
                .collect();
            tr!(
                "finish.second.why",
                faces = words,
                material = m.name,
                list = list.join("; ")
            )
        };
        let left_out = if left_out.is_empty() {
            String::new()
        } else {
            tr!("finish.left_out", list = left_out.join("; "))
        };
        let names = fit
            .iter()
            .map(|p| p.name.clone())
            .reduce(|list, last| tr!("list.or", list = list, last = last));
        let what = match names {
            None => tr!("finish.none.what", label = label, faces = words),
            Some(p) => tr!(
                "finish.second.what",
                label = label,
                faces = words,
                processes = p
            ),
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
                tr!("finish.second.at", faces = kind_count(kind, faces.len())),
                sentences(&[head.clone(), how, left_out]),
                faces,
                at,
            ),
        ));
    }
    Ok(out)
}
