//! Machine specs with their source page (CamCraftLabs#572): the limits of a known machine (the
//! travel of X, Y and Z and the spindle speed range) from its machine file in machines/, the
//! sourced machine facts that nc-sim reads too, each with the manual page it is printed on. A
//! picked machine's travel is the rating's travel; MACH-TRAVEL, MACH-NEAR-TRAVEL and
//! MACH-SPINDLE-SPEED cite the facts. The files carry no spindle taper, longest tool or largest
//! tool diameter yet (`NOT_IN_FILES`), and the lowest spindle speed is listed but not checked:
//! the settings name no largest tool to check it against.
//! Provenance: the machine files' own facts (machines/*.toml, written from the makers' operator
//! manuals in our own words, with the page of each value); our own reader and rule.

use crate::geom::V;
use crate::machines::{MM_PER_INCH, short};
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use crate::text::{f0, sentences, t, tr};
use findings::Source;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SPINDLE_RULE: &str = "MACH-SPINDLE-SPEED";

/// The machine files, by id: the file name, which is also CamCraft's machine file name and the id
/// of the machine in data/machinability/machines.json. A file is a spec only when its travel is
/// printed in a manual (`all`); the generic LinuxCNC mill is CamCraft's own numbers, so it is not.
const FILES: &[(&str, &str)] = &[
    (
        "linuxcnc-3axis",
        include_str!("../../../machines/linuxcnc-3axis.toml"),
    ),
    (
        "tormach-770mx",
        include_str!("../../../machines/tormach-770mx.toml"),
    ),
];

/// Limits that CamCraftLabs#572 names and that no machine file carries yet: not checked. These
/// are the ids of their names (text/en/).
pub const NOT_IN_FILES: [&str; 3] = [
    "machine.missing.taper",
    "machine.missing.longest_tool",
    "machine.missing.largest_tool",
];

#[derive(Deserialize)]
struct File {
    name: String,
    units: String,
    travel: Axes,
    #[serde(default)]
    spindle: Option<Rpm>,
    #[serde(default)]
    sources: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
struct Axes {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Deserialize)]
struct Rpm {
    min_rpm: Option<f64>,
    max_rpm: Option<f64>,
}

/// One limit of a machine, as its file gives it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fact {
    /// The key of the value in the file's `[sources]`: `travel.x`, `spindle.max_rpm` ...
    pub key: String,
    /// In mm for a travel, in rpm for a spindle speed.
    pub value: f64,
    /// `mm` or `rpm`.
    pub unit: String,
    /// The page of the operator manual that prints it.
    pub page: u32,
    /// The file's source of the value: the manuals, their versions and pages.
    pub source: String,
}

/// The limits of one machine with specs.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Spec {
    /// The machine file name without `.toml` (`tormach-770mx`).
    pub id: String,
    pub name: String,
    /// X, Y and Z travel.
    pub travel: [Fact; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_rpm: Option<Fact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rpm: Option<Fact>,
    /// The limits the file has no manual fact for: not checked.
    pub missing: Vec<String>,
}

impl Spec {
    /// The travel X, Y, Z in mm.
    pub fn travel_mm(&self) -> V {
        self.travel.clone().map(|f| f.value)
    }
}

/// A value printed in a manual: its page and source, or None for any other entry (a text alone
/// is not a manual value; nc-sim reads it the same way).
fn manual(sources: &BTreeMap<String, toml::Value>, key: &str) -> Option<(u32, String)> {
    let t = sources.get(key)?.as_table()?;
    if t.get("basis")?.as_str()? != "manual" {
        return None;
    }
    let page = u32::try_from(t.get("page")?.as_integer()?)
        .ok()
        .filter(|p| *p > 0)?;
    let source = t.get("source")?.as_str()?.trim();
    (!source.is_empty()).then(|| (page, source.to_string()))
}

fn fact(f: &File, key: &str, value: f64, unit: &str, scale: f64) -> Option<Fact> {
    // Rounded to 0.1 um, so 14 in reads 355.6 mm as machines.json writes it.
    let value = (value * scale * 1e4).round() / 1e4;
    if !(value.is_finite() && value > 0.0 && value <= 100_000.0) {
        return None;
    }
    let (page, source) = manual(&f.sources, key)?;
    Some(Fact {
        key: key.to_string(),
        value,
        unit: unit.to_string(),
        page,
        source,
    })
}

/// The spec of one machine file, or None when its travel is not printed in a manual.
fn read(id: &str, text: &str) -> Result<Option<Spec>, String> {
    let f: File = toml::from_str(text).map_err(|e| tr!("data.machine_file", id = id, error = e))?;
    let scale = match f.units.as_str() {
        "inch" => MM_PER_INCH,
        "mm" => 1.0,
        u => return Err(tr!("machine.file.units", id = id, units = u)),
    };
    let axes = [
        ("travel.x", f.travel.x),
        ("travel.y", f.travel.y),
        ("travel.z", f.travel.z),
    ];
    let [Some(x), Some(y), Some(z)] = axes.map(|(k, v)| fact(&f, k, v, "mm", scale)) else {
        return Ok(None);
    };
    let rpm = |key: &str, v: Option<f64>| v.and_then(|v| fact(&f, key, v, "rpm", 1.0));
    let (min_rpm, max_rpm) = match &f.spindle {
        Some(s) => (
            rpm("spindle.min_rpm", s.min_rpm),
            rpm("spindle.max_rpm", s.max_rpm),
        ),
        None => (None, None),
    };
    if let (Some(lo), Some(hi)) = (&min_rpm, &max_rpm)
        && lo.value > hi.value
    {
        return Err(tr!("machine.file.speeds", id = id));
    }
    let mut missing: Vec<String> = NOT_IN_FILES.map(|id| t(id).to_string()).to_vec();
    if min_rpm.is_none() {
        missing.push(t("machine.missing.lowest_speed").into());
    }
    if max_rpm.is_none() {
        missing.push(t("machine.missing.top_speed").into());
    }
    Ok(Some(Spec {
        id: id.to_string(),
        name: f.name,
        travel: [x, y, z],
        min_rpm,
        max_rpm,
        missing,
    }))
}

/// The machines that have specs: those whose travel is printed in a manual, in id order.
pub fn all() -> Result<Vec<Spec>, String> {
    let mut out = Vec::new();
    for (id, text) in FILES {
        out.extend(read(id, text)?);
    }
    Ok(out)
}

/// The spec of the machine with this id (case ignored, `.mch` allowed), or None when the machine
/// has none.
pub fn find(id: &str) -> Result<Option<Spec>, String> {
    let key = id.trim().to_lowercase();
    let key = key.strip_suffix(".mch").unwrap_or(&key);
    Ok(all()?.into_iter().find(|m| m.id == key))
}

/// The machine list as JSON (`machinability machines --format json`, MCP `list_machines`): each
/// machine as machines.json gives it, and a machine with specs also with `has_specs: true` and its
/// `specs` (the limits with their manual pages).
pub fn listed(list: &[crate::machines::Machine]) -> Result<serde_json::Value, String> {
    let bad = |e: serde_json::Error| tr!("data.machines_json", error = e);
    let specs = all()?;
    let mut out = Vec::new();
    for m in list {
        let mut v = serde_json::to_value(m).map_err(bad)?;
        if let (Some(o), Some(s)) = (v.as_object_mut(), specs.iter().find(|s| s.id == m.id)) {
            o.insert("has_specs".into(), true.into());
            let s = serde_json::to_value(s).map_err(bad)?;
            o.insert("specs".into(), s);
        }
        out.push(v);
    }
    Ok(serde_json::Value::Array(out))
}

/// Picks the machine `id` for the rating: when it has specs, its travel is the travel and the
/// findings cite its facts (true); otherwise the settings keep no spec machine (false).
pub fn pick(s: &mut Settings, id: &str) -> Result<bool, String> {
    match find(id)? {
        Some(m) => {
            s.travel = Some(m.travel_mm());
            s.machine = Some(m.id);
            Ok(true)
        }
        None => {
            s.machine = None;
            Ok(false)
        }
    }
}

/// The settings as the rating uses them, with the spec of the picked machine: its travel wins over
/// any other, so a cited page always belongs to the number that was checked. An id with no spec
/// is an error (validated before the checks run).
pub fn settle(s: &Settings) -> Result<(Settings, Option<Spec>), String> {
    let Some(id) = s.machine.as_deref() else {
        return Ok((s.clone(), None));
    };
    let Some(m) = find(id)? else {
        let ids: Vec<String> = all()?.into_iter().map(|m| m.id).collect();
        return Err(tr!("machine.no_specs", id = id, ids = ids.join(", ")));
    };
    let mut out = s.clone();
    out.travel = Some(m.travel_mm());
    Ok((out, Some(m)))
}

/// `Tormach 770MX travel.x 355.6 mm (machines/tormach-770mx.toml: 14 in in UM10587 ... p. 33)`.
pub fn cited(m: &Spec, f: &Fact) -> String {
    tr!(
        "machine.fact.cited",
        machine = m.name,
        key = f.key,
        value = short(f.value),
        unit = f.unit,
        id = m.id,
        source = f.source
    )
}

/// The finding's source: the machine fact and its manual page.
pub fn source(m: &Spec, f: &Fact) -> Source {
    Source {
        document: Some(tr!(
            "machine.fact.document",
            machine = m.name,
            id = m.id,
            key = f.key,
            source = f.source
        )),
        page: Some(f.page),
        ncfact: None,
    }
}

/// Adds the machine facts to the travel findings: the reason names each travel it rests on with
/// its source, and MACH-TRAVEL (our own rule, with no book) takes the fact as its source.
/// MACH-NEAR-TRAVEL keeps its books as the source and names the fact in its reason.
pub fn cite(hits: &mut [Hit], m: &Spec) {
    for h in hits {
        let axes: Vec<usize> = match h.finding.rule_id.as_str() {
            "MACH-TRAVEL" => vec![0, 1, 2],
            "MACH-NEAR-TRAVEL" => crate::near::axis_of(h.finding.location.detail.as_deref())
                .into_iter()
                .collect(),
            _ => continue,
        };
        let facts: Vec<&Fact> = axes.iter().filter_map(|&k| m.travel.get(k)).collect();
        let Some(first) = facts.first() else { continue };
        if h.finding.rule_id == "MACH-TRAVEL" {
            h.finding.why.source = source(m, first);
        }
        let text: Vec<String> = facts.iter().map(|f| cited(m, f)).collect();
        let why = std::mem::take(&mut h.finding.why.text);
        let limit = tr!("machine.fact.why", facts = text.join("; "));
        h.finding.why.text = sentences(&[why, limit]);
    }
}

/// MACH-SPINDLE-SPEED: the smallest tool needs more rpm for the catalogue's starting surface
/// speed of the material than the picked machine's top spindle speed. Nothing when the machine
/// file gives no top speed or the catalogue has no row for the material.
pub fn spindle(
    rules: &Rules,
    m: &Spec,
    s: &Settings,
    mat: (&str, &Material),
    at: V,
) -> Result<Vec<Hit>, String> {
    let Some(top) = &m.max_rpm else {
        return Ok(Vec::new());
    };
    let table = crate::freeform::table()?;
    let Some(feed) = table.feed(mat.0, &mat.1.group) else {
        return Ok(Vec::new());
    };
    let d_mm = 2.0 * s.tool_min_radius;
    let d_in = d_mm / MM_PER_INCH;
    if !(d_in.is_finite() && d_in > 0.0) {
        return Ok(Vec::new());
    }
    let want = feed.sfm * 12.0 / (std::f64::consts::PI * d_in);
    if !want.is_finite() || want <= top.value {
        return Ok(Vec::new());
    }
    let mut h = hit(
        rules,
        HitSpec {
            rule: SPINDLE_RULE,
            severity: None,
            what: tr!(
                "speed.what",
                tool = short(d_mm),
                rpm = f0(want),
                material = feed.material,
                machine = m.name,
                top = f0(top.value)
            ),
            detail: tr!("speed.at", tool = short(d_mm)),
            measure: Some((
                tr!("speed.rpm", rpm = f0(want)),
                tr!("speed.rpm", rpm = f0(top.value)),
            )),
            extra: sentences(&[
                tr!(
                    "speed.why",
                    percent = f0(100.0 * top.value / want),
                    sfm = f0(feed.sfm),
                    source = feed.source
                ),
                tr!("machine.fact.why", facts = cited(m, top)),
            ]),
            faces: Vec::new(),
            at,
        },
    );
    h.finding.why.source = source(m, top);
    Ok(vec![h])
}

#[cfg(test)]
#[path = "specs_tests.rs"]
mod tests;
