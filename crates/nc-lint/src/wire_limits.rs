//! Wire EDM machine limits: the axis travels and taper angles of one machine model, each with
//! the document and page it comes from, or marked "no source found" (CamCraftLabs#590).
//! Provenance: our own TOML format; the values are the makers' manuals and spec sheets, as
//! listed in docs/decisions/590-wedm-limits-sources.md and docs/decisions/590-wedm-limits-data.md.
//!
//! These are facts of a machine, not of its control: the control's word ranges are in
//! `data/ncfacts`, and they disregard what the machine can do (a ROBOFIL accepts a 45 deg
//! taper word; the ROBOFIL 240 cuts 30 deg only with its 13 mm nozzle, 45 deg only with a
//! kit). One file per model in `machines/wire-edm/`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

mod embedded;
mod text;
pub use embedded::{builtin, builtin_all, is_wire_control};
use text::{is_id, positive, text_ok};

/// One wire EDM machine model.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireMachine {
    /// The model, as its maker names it.
    pub model: String,
    pub maker: String,
    /// The ncfacts control id of its control (`data/ncfacts/<control>.jsonl`), when Labs has one.
    #[serde(default)]
    pub control: Option<String>,
    /// How a program gives the taper angle; absent when no source says it for this model.
    #[serde(default)]
    pub taper_word: Option<TaperWord>,
    /// Unit of every length in the file: `mm` or `inch`.
    pub units: String,
    /// The documents the values come from, by a short key that the values name in `doc`.
    pub documents: BTreeMap<String, Document>,
    pub travel: Travel,
    pub taper: Taper,
    /// The tallest part the machine takes, when a cited page gives it.
    #[serde(default)]
    pub max_part_height: Option<Sourced>,
}

/// A document: a manual or a maker's spec sheet or brochure.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Public title and part number. Never a file name or a path.
    pub title: String,
    #[serde(default)]
    pub edition: Option<String>,
    pub kind: DocKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DocKind {
    /// An operator, maintenance, training or options manual of the machine.
    Manual,
    /// A maker's brochure, catalogue or technical data sheet.
    MakerSpec,
}

/// The word that gives the taper angle in a program (`data/ncfacts/<control>.jsonl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaperWord {
    /// `T`, with G51 and G52: the ROBOFIL 240 to X90 and the FI X40.
    RobofilT,
    /// `A`, with G28, G29 and G30: the ROBOFIL 190 to 510P.
    RobofilA,
    /// `A`, with G51 and G52: Sodick Mark 21/25 and LN1W/LN2W.
    SodickA,
}

/// The five axes. Every axis is written, with a value or as "no source found".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    pub x: Axis,
    pub y: Axis,
    pub z: Axis,
    pub u: Axis,
    pub v: Axis,
}

/// One axis: a length of travel, a travel each way from the centre, or no source.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Axis {
    /// The whole length of travel.
    #[serde(default)]
    pub value: Option<f64>,
    /// The travel each way from the centre (a page that says "+/- 60" or "per side").
    #[serde(default)]
    pub plus_minus: Option<f64>,
    /// What was searched, when no page gives the value.
    #[serde(default)]
    pub no_source: Option<String>,
    #[serde(default)]
    pub doc: Option<String>,
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub pdf_page: Option<u32>,
    #[serde(default)]
    pub note: Option<String>,
}

impl Axis {
    /// The whole length of travel, when a page gives it: `value`, or twice `plus_minus`.
    pub fn stroke(&self) -> Option<f64> {
        self.value.or(self.plus_minus.map(|h| 2.0 * h))
    }
}

/// The taper angles of the machine.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taper {
    /// The largest angle with the machine as delivered and set up for standard use: the guides
    /// and the nozzles fitted on delivery. A larger nozzle, even one in the tooling supplied
    /// with the machine, goes in `other`. Several entries when the page gives the angle at
    /// more than one part height.
    #[serde(default)]
    pub standard: Vec<TaperLimit>,
    /// What was searched, when no page gives the standard angle.
    #[serde(default)]
    pub standard_no_source: Option<String>,
    /// Angles that hold only with a named setup: an option kit, a nozzle, a guide.
    #[serde(default)]
    pub other: Vec<TaperLimit>,
    /// The limit by part thickness: atan(U travel each way / (thickness + offset)).
    #[serde(default)]
    pub formula: Option<TaperFormula>,
}

/// One taper angle, either way from vertical, in degrees.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaperLimit {
    pub deg: f64,
    /// The page gives the angle as one that is not reached ("taper < 10°"): only a smaller
    /// angle holds. Without it, the angle itself holds ("up to 30°").
    #[serde(default)]
    pub below: bool,
    /// The part height at which the angle holds, in the file's unit, when the page gives one.
    #[serde(default)]
    pub height: Option<f64>,
    /// The setup the angle needs (required in `other`, absent in `standard`).
    #[serde(default)]
    pub setup: Option<String>,
    pub doc: String,
    pub page: String,
    #[serde(default)]
    pub pdf_page: Option<u32>,
    #[serde(default)]
    pub note: Option<String>,
}

impl TaperLimit {
    /// Whether a taper of `deg` either way from vertical is within this limit.
    pub fn allows(&self, deg: f64) -> bool {
        if self.below {
            deg.abs() < self.deg
        } else {
            deg.abs() <= self.deg
        }
    }
}

/// The taper limit by part thickness that the Sodick manuals give.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaperFormula {
    /// Added to the part thickness, in the file's unit.
    pub offset: f64,
    pub doc: String,
    pub page: String,
    #[serde(default)]
    pub note: Option<String>,
}

/// A single sourced value.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sourced {
    pub value: f64,
    pub doc: String,
    pub page: String,
    #[serde(default)]
    pub pdf_page: Option<u32>,
    #[serde(default)]
    pub note: Option<String>,
}

impl WireMachine {
    /// Reads and checks one machine file.
    pub fn from_toml(text: &str) -> Result<WireMachine, String> {
        let m: WireMachine = toml::from_str(text).map_err(|e| e.to_string())?;
        m.check()?;
        Ok(m)
    }

    /// The rules that serde cannot say: every value has a document and a page, every missing
    /// value says what was searched, and no text is a path.
    pub fn check(&self) -> Result<(), String> {
        text_ok("model", &self.model)?;
        text_ok("maker", &self.maker)?;
        if !["mm", "inch"].contains(&self.units.as_str()) {
            return Err(format!("units `{}`: `mm` or `inch`", self.units));
        }
        if let Some(c) = &self.control
            && !is_id(c)
        {
            return Err(format!("control `{c}` is not an ncfacts id"));
        }
        if self.documents.is_empty() {
            return Err("no documents".into());
        }
        for (key, d) in &self.documents {
            if !is_id(key) {
                return Err(format!("documents.{key}: the key is not a lower-case id"));
            }
            text_ok(&format!("documents.{key}.title"), &d.title)?;
            if let Some(e) = &d.edition {
                text_ok(&format!("documents.{key}.edition"), e)?;
            }
        }
        let t = &self.travel;
        for (name, a) in [
            ("x", &t.x),
            ("y", &t.y),
            ("z", &t.z),
            ("u", &t.u),
            ("v", &t.v),
        ] {
            self.axis_ok(name, a)?;
        }
        self.taper_ok()?;
        if let Some(h) = &self.max_part_height {
            positive("max_part_height", h.value)?;
            let at = "max_part_height";
            self.cite_ok(at, (&h.doc, &h.page, h.pdf_page), h.note.as_deref())?;
        }
        Ok(())
    }

    fn axis_ok(&self, name: &str, a: &Axis) -> Result<(), String> {
        let at = format!("travel.{name}");
        let given = [
            a.value.is_some(),
            a.plus_minus.is_some(),
            a.no_source.is_some(),
        ];
        if given.iter().filter(|g| **g).count() != 1 {
            return Err(format!(
                "{at}: exactly one of `value`, `plus_minus` or `no_source`"
            ));
        }
        if let Some(why) = &a.no_source {
            text_ok(&at, why)?;
            if let Some(n) = &a.note {
                text_ok(&format!("{at}.note"), n)?;
            }
            if a.doc.is_some() || a.page.is_some() || a.pdf_page.is_some() {
                return Err(format!("{at}: `no_source` names no document or page"));
            }
            return Ok(());
        }
        positive(&at, a.stroke().unwrap_or(0.0))?;
        match (&a.doc, &a.page) {
            (Some(doc), Some(page)) => {
                self.cite_ok(&at, (doc, page, a.pdf_page), a.note.as_deref())
            }
            _ => Err(format!("{at}: a value needs `doc` and `page`")),
        }
    }

    fn taper_ok(&self) -> Result<(), String> {
        let t = &self.taper;
        match (t.standard.is_empty(), &t.standard_no_source) {
            (false, None) => {}
            (true, Some(why)) => text_ok("taper.standard_no_source", why)?,
            _ => {
                return Err(
                    "taper: exactly one of `standard` (one entry or more) or `standard_no_source`"
                        .into(),
                );
            }
        }
        for (i, l) in t.standard.iter().enumerate() {
            let at = format!("taper.standard[{i}]");
            if l.setup.is_some() {
                return Err(format!(
                    "{at}: a standard angle has no `setup`; use `other`"
                ));
            }
            self.limit_ok(&at, l)?;
        }
        for (i, l) in t.other.iter().enumerate() {
            let at = format!("taper.other[{i}]");
            match &l.setup {
                Some(s) => text_ok(&at, s)?,
                None => return Err(format!("{at}: needs `setup`")),
            }
            self.limit_ok(&at, l)?;
        }
        if let Some(f) = &t.formula {
            positive("taper.formula.offset", f.offset)?;
            let at = "taper.formula";
            self.cite_ok(at, (&f.doc, &f.page, None), f.note.as_deref())?;
        }
        Ok(())
    }

    fn limit_ok(&self, at: &str, l: &TaperLimit) -> Result<(), String> {
        if !(l.deg > 0.0 && l.deg < 90.0) {
            return Err(format!("{at}: deg {} is not between 0 and 90", l.deg));
        }
        if let Some(h) = l.height {
            positive(&format!("{at}.height"), h)?;
        }
        self.cite_ok(at, (&l.doc, &l.page, l.pdf_page), l.note.as_deref())
    }

    /// A known document and a usable page: the printed page, and the PDF page (from 1) when
    /// the printed page has no number.
    fn cite_ok(
        &self,
        at: &str,
        (doc, page, pdf_page): (&str, &str, Option<u32>),
        note: Option<&str>,
    ) -> Result<(), String> {
        if !self.documents.contains_key(doc) {
            return Err(format!("{at}: unknown document `{doc}`"));
        }
        text_ok(&format!("{at}.page"), page)?;
        match pdf_page {
            Some(0) => return Err(format!("{at}.pdf_page: PDF pages count from 1")),
            None if !page.chars().any(|c| c.is_ascii_digit()) => {
                return Err(format!(
                    "{at}: page `{page}` has no number, so `pdf_page` is needed"
                ));
            }
            _ => {}
        }
        if let Some(n) = note {
            text_ok(&format!("{at}.note"), n)?;
        }
        Ok(())
    }
}

/// Reads every `*.toml` of a folder, sorted by file name; the file stem is the machine id.
pub fn load_dir(dir: &Path) -> Result<Vec<(String, WireMachine)>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut paths = Vec::new();
    for e in entries {
        let p = e.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if p.extension().and_then(|x| x.to_str()) == Some("toml") {
            paths.push(p);
        }
    }
    paths.sort();
    let mut out = Vec::new();
    for p in paths {
        let id = p
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("{}: file name is not UTF-8", p.display()))?
            .to_string();
        if !is_id(&id) {
            return Err(format!(
                "{}: the file name is not a lower-case id",
                p.display()
            ));
        }
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let m = WireMachine::from_toml(&text).map_err(|e| format!("{}: {e}", p.display()))?;
        out.push((id, m));
    }
    Ok(out)
}
