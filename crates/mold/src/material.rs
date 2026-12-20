//! The plastics of the part check (CamCraftLabs#232): wall range and strippable undercut, read
//! from the plastic rows of the material table of CamCraftLabs#231 (data/mold/materials.json,
//! values `wall` and `strip_undercut`, each with its source and page). A row may name an open
//! question instead of a wall range or a strip limit when no page gives one (CamCraftLabs#609);
//! the check then says that the wall is not checked, and strips nothing. A row may also raise
//! the draft limit (`draft_min`) and carry a note for tight inside bends (`bend`). Each plastic
//! names its `family` (CamCraftLabs#649). A glass-filled grade also names the share it takes
//! along the flow and the note on the across-flow shrinkage (`shrink_flow`, `shrink_cross`,
//! CamCraftLabs#645).
//! Provenance: our own code; the numbers and their sources are in the data, from
//! docs/decisions/226-mold-research.md, section 5.1, and the issues CamCraftLabs#609 and
//! CamCraftLabs#645.

use crate::data::{Row, Table, Value, materials};
use crate::rules::Rules;

/// The material when none is given.
pub const DEFAULT: &str = "pp";

/// The row kind of the materials that the part check takes.
pub const KIND: &str = "plastic";

/// A number or a text of a row with its source id and page.
#[derive(Debug, Clone)]
pub struct Cited {
    pub value: Option<f64>,
    pub text: Option<String>,
    pub src: String,
    pub page: String,
}

impl Cited {
    fn of(v: &Value) -> Cited {
        Cited {
            value: v.min.or(v.max),
            text: v.text.clone(),
            src: v.src.clone().unwrap_or_default(),
            page: v.page.clone().unwrap_or_default(),
        }
    }

    /// The source as a finding names it: the registry's cite and the page.
    pub fn cite(&self, rules: &Rules) -> String {
        let doc = rules
            .sources
            .get(&self.src)
            .map_or(self.src.as_str(), |s| s.cite.as_str());
        let page = self.page.trim();
        if page.starts_with("PDF") || page.contains("read 20") {
            format!("{doc}, {page}")
        } else {
            format!("{doc}, p. {page}")
        }
    }
}

/// The family of a plastic, which sets how much its walls may vary (MOLD-WALL-VAR).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Amorphous,
    Semicrystalline,
    /// Glass-filled: low shrink, whatever its base resin.
    Filled,
}

impl Family {
    fn of(id: &str, row: &Row) -> Result<Family, String> {
        match row.family.as_deref() {
            Some("amorphous") => Ok(Family::Amorphous),
            Some("semicrystalline") => Ok(Family::Semicrystalline),
            Some("filled") => Ok(Family::Filled),
            other => Err(format!(
                "material '{id}': family {} is not amorphous, semicrystalline or filled",
                other.unwrap_or("(none)")
            )),
        }
    }

    pub fn words(self) -> String {
        crate::catalog::tr!(match self {
            Family::Amorphous => "family.amorphous",
            Family::Semicrystalline => "family.semicrystalline",
            Family::Filled => "family.filled",
        })
    }
}

#[derive(Debug, Clone)]
pub struct Material {
    pub name: String,
    /// The resin family; None for a metal of the casting check.
    pub family: Option<Family>,
    /// Thinnest and thickest wall, in mm; None when no checked source gives the range.
    pub wall_mm: Option<[f64; 2]>,
    /// The open question that holds the wall range, when it is not known.
    pub wall_open: Option<String>,
    /// The largest strippable undercut, in per cent (the part must stay below it); None when no
    /// checked source gives one, so nothing is stripped.
    pub strip_pct: Option<f64>,
    /// The open question that holds the strip limit, when it is not known.
    pub strip_open: Option<String>,
    /// The least draft in degrees the material needs on every face along the pull, when its
    /// row raises the limit of MOLD-DRAFT.
    pub draft_min: Option<Cited>,
    /// A note for an L or U section with a tight inside bend (glass-filled grades).
    pub bend: Option<Cited>,
    /// Rib/boss wall ratios for cosmetic and hidden faces, Bayer Table 2-1.
    pub rib_minimal: Option<Cited>,
    pub rib_slight: Option<Cited>,
    /// The grade carries glass fibre (the `glass_filled` flag of its row).
    pub glass_filled: bool,
    /// How a fibre-filled grade shrinks (MOLD-SHRINK-ANISO); None for an unfilled resin.
    pub glass: Option<Cited>,
    /// The shrinkage a fibre-filled grade takes along the flow, as a share of the across-flow
    /// shrinkage (CamCraftLabs#645); None for an unfilled resin. A text, because the source gives
    /// a common share and a lower one for some cases of strongly linear flow, and no limit.
    pub shrink_flow: Option<Cited>,
    /// The note on the across-flow shrinkage of a fibre-filled grade (CamCraftLabs#645); None
    /// for an unfilled resin.
    pub shrink_cross: Option<Cited>,
}

/// A value the part check needs: known, or held by an open question of the row.
enum Got<'a> {
    Known(&'a Value),
    Open(String),
}

/// A checked value of the row in the unit the part check needs, or the open question that
/// holds it. A missing value, or one that is neither, is an error.
fn value<'a>(id: &str, row: &'a Row, key: &str, unit: &str) -> Result<Got<'a>, String> {
    let v = row
        .values
        .get(key)
        .ok_or(format!("material '{id}': no {key} in materials.json"))?;
    if let (Some(q), false) = (&v.open, v.checked) {
        return Ok(Got::Open(q.clone()));
    }
    if !v.checked || !v.is_known() {
        return Err(format!(
            "material '{id}': {key} is not from a checked source"
        ));
    }
    if v.unit.as_deref() != Some(unit) {
        return Err(format!("material '{id}': {key} is not in {unit}"));
    }
    Ok(Got::Known(v))
}

/// An optional checked value of the row (absent: None).
fn optional(id: &str, row: &Row, key: &str, unit: Option<&str>) -> Result<Option<Cited>, String> {
    let Some(v) = row.values.get(key) else {
        return Ok(None);
    };
    if !v.checked || !v.is_known() {
        return Err(format!(
            "material '{id}': {key} is not from a checked source"
        ));
    }
    if unit.is_some() && v.unit.as_deref() != unit {
        return Err(format!(
            "material '{id}': {key} is not in {}",
            unit.unwrap_or_default()
        ));
    }
    Ok(Some(Cited::of(v)))
}

/// The part-check numbers of one plastic row.
pub fn from_row(id: &str, row: &Row) -> Result<Material, String> {
    let (wall_mm, wall_open) = match value(id, row, "wall", "mm")? {
        Got::Open(q) => (None, Some(q)),
        Got::Known(w) => {
            let (Some(lo), Some(hi)) = (w.min, w.max) else {
                return Err(format!("material '{id}': wall needs a min and a max"));
            };
            (Some([lo, hi]), None)
        }
    };
    let (strip_pct, strip_open) = match value(id, row, "strip_undercut", "%")? {
        Got::Open(q) => (None, Some(q)),
        Got::Known(s) => (
            Some(
                s.max
                    .ok_or(format!("material '{id}': strip_undercut needs a max"))?,
            ),
            None,
        ),
    };
    let draft_min = optional(id, row, "draft_min", Some("deg"))?;
    if draft_min.as_ref().is_some_and(|d| d.value.is_none()) {
        return Err(format!("material '{id}': draft_min needs a number"));
    }
    let bend = optional(id, row, "bend", None)?;
    if bend.as_ref().is_some_and(|b| b.text.is_none()) {
        return Err(format!("material '{id}': bend needs a text"));
    }
    let rib_minimal = optional(id, row, "rib_minimal", Some("ratio"))?;
    let rib_slight = optional(id, row, "rib_slight", Some("ratio"))?;
    if rib_minimal.is_some() != rib_slight.is_some() {
        return Err(format!("material '{id}': both rib ratios are required"));
    }
    if let (Some(lo), Some(hi)) = (&rib_minimal, &rib_slight)
        && !matches!((lo.value, hi.value), (Some(a), Some(b)) if a > 0.0 && a <= b && b <= 1.0)
    {
        return Err(format!(
            "material '{id}': rib ratios need 0 < minimal <= slight <= 1"
        ));
    }
    let glass = optional(id, row, "shrink_glass", None)?;
    if glass.as_ref().is_some_and(|g| g.text.is_none()) {
        return Err(format!("material '{id}': shrink_glass needs a text"));
    }
    let shrink_flow = optional(id, row, "shrink_flow", None)?;
    let shrink_cross = optional(id, row, "shrink_cross", None)?;
    if row.glass_filled {
        // A fibre-filled grade carries its two shrinkage directions (CamCraftLabs#645).
        for (key, cited) in [
            ("shrink_flow", &shrink_flow),
            ("shrink_cross", &shrink_cross),
        ] {
            if cited.as_ref().is_none_or(|c| c.text.is_none()) {
                return Err(format!(
                    "material '{id}': a glass-filled grade needs a {key} text"
                ));
            }
        }
    }
    Ok(Material {
        name: row.name.clone(),
        family: Some(Family::of(id, row)?),
        wall_mm,
        wall_open,
        strip_pct,
        strip_open,
        draft_min,
        bend,
        rib_minimal,
        rib_slight,
        glass_filled: row.glass_filled,
        glass,
        shrink_flow,
        shrink_cross,
    })
}

/// The ids of the materials that the part check takes.
pub fn ids(t: &Table) -> Vec<String> {
    t.rows
        .iter()
        .filter(|(_, r)| r.kind == KIND)
        .map(|(id, _)| id.clone())
        .collect()
}

/// The material with this id (case does not matter).
pub fn lookup(id: &str) -> Result<(String, Material), String> {
    let t = materials()?;
    let key = id.trim().to_ascii_lowercase();
    match t.rows.get(&key).filter(|r| r.kind == KIND) {
        Some(row) => Ok((key.clone(), from_row(&key, row)?)),
        None => Err(format!(
            "material '{id}': use one of {}",
            ids(&t).join(", ")
        )),
    }
}

/// Problems with the plastics of the table: a plastic without the numbers of the part check
/// (or the open question that holds them), ranges that are not ranges, limits that are not per
/// cents, a draft that is not an angle, a default that is not a plastic.
pub fn check_table(t: &Table) -> Vec<String> {
    let mut out = Vec::new();
    if !ids(t).iter().any(|id| id == DEFAULT) {
        out.push(format!("default '{DEFAULT}' is not a plastic"));
    }
    for (id, row) in t.rows.iter().filter(|(_, r)| r.kind != KIND) {
        if row.family.is_some() {
            out.push(format!("{id}: a {} has no resin family", row.kind));
        }
    }
    for id in ids(t) {
        let Some(row) = t.rows.get(&id) else { continue };
        match from_row(&id, row) {
            Err(e) => out.push(e),
            Ok(m) => {
                if let Some([lo, hi]) = m.wall_mm
                    && !(lo > 0.0 && hi > lo)
                {
                    out.push(format!("{id}: wall [{lo}, {hi}] is not a range above 0"));
                }
                if let Some(p) = m.strip_pct
                    && !(p > 0.0 && p < 100.0)
                {
                    out.push(format!("{id}: strip_undercut {p} is not a per cent"));
                }
                if let Some(d) = m.draft_min.as_ref().and_then(|d| d.value)
                    && !(d > 0.0 && d < 45.0)
                {
                    out.push(format!("{id}: draft_min {d} is not an angle of draft"));
                }
            }
        }
    }
    out
}
