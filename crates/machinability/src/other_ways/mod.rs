//! Another way to make the part (CamCraftLabs#1296): the most useful advice about a part can be
//! "do not mill this". The analysis sees a bent strip, a turned part, a flat outline, simple pieces
//! in one block, a block that becomes chips, and a part that a print can try first, and says which
//! way fits and what it costs. It stands above the findings, is no finding and changes no score;
//! when milling is right it says nothing.
//! Provenance: our own geometry on the reader's faces and mesh. The limits are our own; the numbers
//! about bending and cutting, and the metals that are welded, are in
//! data/machinability/other-ways.json with the page that each is from.

pub mod bend;
mod pieces;
mod plate;
mod rings;
mod turn;
mod unroll;

pub use unroll::Skin;

pub(crate) use turn::revolved;

use crate::brep::Brep;
use crate::checks::waste;
use crate::finish;
use crate::geom::Mesh;
use crate::material::Material;
use crate::render::esc;
use crate::settings::Settings;
use crate::sheet::Sheet;
use crate::table::wrap;
use crate::text::{f0, sentences, t, tr};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// From this share of the block on, the advice names how much becomes chips (CamCraftLabs#1296).
pub const CHIPS: f64 = 0.8;
/// A part that leaves less than this share of its block as chips is a simple block: a print has
/// nothing to show about it. Our own number.
const PRINT_CHIPS: f64 = 0.5;
/// The machines and tools that the owner of the design can say are there.
pub const OWN: [&str; 8] = [
    "mill", "lathe", "press", "vise", "saw", "waterjet", "laser", "printer",
];

/// One other way to make the part.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OtherWay {
    /// `bend`, `turn`, `plate`, `pieces`, `print` or `waste`.
    pub id: String,
    /// What the analysis saw, and what to do.
    pub what: String,
    /// The sizes, the places and the limits of this part.
    pub detail: String,
    /// What this way costs against milling.
    pub cost: String,
    /// Any one of these does the work (ids of [`OWN`]); empty when none of them does.
    pub tools: Vec<String>,
    /// Whether the owner has one of `tools`; None when the settings do not say what is there.
    pub have: Option<bool>,
    /// The faces that the advice is about; empty for the whole part.
    pub faces: Vec<usize>,
    /// The stock in mm: thickness, width and length of the flat piece, or diameter twice and length.
    pub size: Option<[f64; 3]>,
    /// Where the numbers about bending or cutting are from.
    pub sources: Vec<String>,
}

impl OtherWay {
    fn new(id: &str, what: String, detail: &[String], cost: String, tools: &[&str]) -> Self {
        OtherWay {
            id: id.into(),
            what,
            detail: sentences(detail),
            cost,
            tools: tools.iter().map(|t| t.to_string()).collect(),
            have: None,
            faces: Vec::new(),
            size: None,
            sources: Vec::new(),
        }
    }

    /// The advice in sentences.
    pub fn text(&self) -> String {
        let all = [self.what.clone(), self.rest()].into_iter();
        sentences(&all.filter(|s| !s.is_empty()).collect::<Vec<_>>())
    }

    /// What follows `what`: the numbers, whether the machine is there, the cost and the sources.
    pub fn rest(&self) -> String {
        let have = match self.have {
            Some(true) => t("way.have").to_string(),
            Some(false) => t("way.have_not").to_string(),
            None => String::new(),
        };
        let mut all = vec![self.detail.clone(), have, self.cost.clone()];
        if !self.sources.is_empty() {
            all.push(tr!("way.source", sources = self.sources.join("; ")));
        }
        all.retain(|s| !s.is_empty());
        sentences(&all)
    }
}

/// `Another way to make it: ...`, one line for each way.
pub fn lines(ways: &[OtherWay]) -> Vec<String> {
    let line = |w: &OtherWay| tr!("way.line", way = w.text());
    ways.iter().map(line).collect()
}

/// The lines of the text report, wrapped at `width`, with an empty line round them.
pub fn paragraphs(ways: &[OtherWay], width: usize) -> String {
    let mut out = String::new();
    for line in lines(ways) {
        out.push('\n');
        for l in wrap(&line, width) {
            out += &format!("{l}\n");
        }
    }
    if !ways.is_empty() {
        out.push('\n');
    }
    out
}

/// The ways as a quote of the Markdown report; `md` makes a text safe.
pub fn markdown(ways: &[OtherWay], md: &impl Fn(&str) -> String) -> String {
    let quote = |l: &String| format!("> {}\n\n", md(l));
    lines(ways).iter().map(quote).collect()
}

/// The ways as a part of the page: a heading, and one paragraph for each.
pub fn html(ways: &[OtherWay]) -> String {
    if ways.is_empty() {
        return String::new();
    }
    let mut out = format!("<h2>{}</h2>\n", esc(t("way.heading")));
    for w in ways {
        let (what, rest) = (esc(&w.what), esc(&w.rest()));
        out += &format!("<p class=\"way\"><strong>{what}</strong> {rest}</p>\n");
    }
    out
}

/// data/machinability/other-ways.json.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub note: String,
    pub neutral_axis: NeutralAxis,
    pub bend_radius: BendRadius,
    pub not_bent: Vec<String>,
    pub cut: Cut,
    pub weld: Weld,
}

/// How thick each tool cuts a plate.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    pub rows: Vec<CutRow>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutRow {
    pub tool: String,
    /// The groups of materials, and the single materials, that the row is for.
    #[serde(default)]
    pub groups: Vec<String>,
    #[serde(default)]
    pub materials: Vec<String>,
    /// In mm.
    pub up_to: f64,
    pub source: String,
}

impl Cut {
    /// The source that says that `tool` cuts this material at `thick` mm; None when none does.
    fn takes(&self, tool: &str, (id, m): (&str, &Material), thick: f64) -> Option<&str> {
        let fits = |r: &&CutRow| {
            let named = r.groups.contains(&m.group) || r.materials.iter().any(|x| x == id);
            r.tool == tool && named && thick <= r.up_to + 0.01
        };
        self.rows.iter().find(fits).map(|r| r.source.as_str())
    }
}

/// The metals of the list that an opened page calls weldable.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weld {
    pub materials: Vec<String>,
    pub sources: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeutralAxis {
    pub k: f64,
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BendRadius {
    pub source: String,
    pub rows: BTreeMap<String, Vec<RadiusRow>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RadiusRow {
    pub up_to: f64,
    pub k: f64,
}

pub fn table() -> Result<Table, String> {
    let json = include_str!("../../../../data/machinability/other-ways.json");
    serde_json::from_str(json).map_err(|e| tr!("data.other_ways", error = e))
}

/// Reads the machines and tools that are there: `lathe, vise`.
pub fn parse_own(text: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split(',').map(|w| w.trim().to_ascii_lowercase()) {
        if word.is_empty() || out.contains(&word) {
            continue;
        }
        if !OWN.contains(&word.as_str()) {
            return Err(tr!("set.own", text = word, list = OWN.join(", ")));
        }
        out.push(word);
    }
    Ok(out)
}

/// A metal: only a metal is bent cold.
fn is_metal(m: &Material) -> bool {
    matches!(m.group.as_str(), "P" | "M" | "K" | "N" | "S")
}

/// Rounds to 1 micrometre, far below what a shop can cut.
fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Whether the way leaves far fewer chips than the block: a print is a trial and makes no part, and
/// a thin ring turned from a bar is mostly chips too. A flat piece and pieces of their own are cut
/// near to size.
fn saves(w: &OtherWay, volume: f64) -> bool {
    match (w.id.as_str(), w.size) {
        ("print", _) => false,
        ("turn", Some([d, _, l])) => 1.0 - volume / (PI / 4.0 * d * d * l) < CHIPS,
        _ => true,
    }
}

/// The skin of the sheet of `sh` when it is unrolled (CamCraftLabs#1296), for the sheet check:
/// a skin that closes on itself, a frame or a tube or a box whose walls run into each other and
/// the floor, is no flat piece to cut and bend, so the part is no bent sheet (CamCraftLabs#1629).
pub fn skin(brep: &Brep, sh: &Sheet) -> Result<Skin, String> {
    let table = table()?;
    Ok(unroll::skin(brep, sh, table.neutral_axis.k))
}

/// The other ways for this part, the one that fits best first. With the owner's machines in the
/// settings, the ways that can be done there come first. `strip` is the part as a sheet of at most
/// [`bend::THIN`].
pub fn find(
    brep: &Brep,
    mesh: &Mesh,
    strip: Option<&Sheet>,
    s: &Settings,
    (id, m): (&str, &Material),
) -> Result<Vec<OtherWay>, String> {
    let table = table()?;
    let metal = is_metal(m);
    let weld = table.weld.materials.iter().any(|x| x == id);
    let strip = strip.filter(|sh| !sh.bends.is_empty());
    let strip = strip.map(|sh| (sh, unroll::skin(brep, sh, table.neutral_axis.k)));
    let mut out: Vec<OtherWay> = Vec::new();
    // The shape is one of these: the first that fits has it.
    if metal && !table.not_bent.iter().any(|x| x == id) {
        out.extend(strip.and_then(|sh| bend::find(brep, sh, (id, m), &table)));
    }
    if out.is_empty() {
        out.extend(turn::find(brep));
    }
    if out.is_empty() {
        out.extend(plate::find(brep, mesh, (id, m), &table.cut));
    }
    let Some(chips) = waste::kept(brep).map(|k| 1.0 - k) else {
        return Ok(out);
    };
    // A tube is bought as a tube, not made of four plates.
    let ring = strip.is_some_and(|(_, skin)| skin == unroll::Skin::Closed);
    if out.is_empty() && !ring {
        out.extend(pieces::find(brep, mesh, chips, (metal, weld)));
    }
    let try_first = m.group == "plastic" || s.prototype;
    if try_first && chips >= PRINT_CHIPS && s.finish_ra >= finish::STANDARD_UM {
        let (what, cost) = (t("way.print.what"), t("way.print.cost"));
        out.push(OtherWay::new(
            "print",
            what.into(),
            &[],
            cost.into(),
            &["printer"],
        ));
    }
    if !s.own.is_empty() {
        for w in &mut out {
            w.have = Some(w.tools.iter().any(|t| s.own.contains(t)));
        }
        out.sort_by_key(|w| w.have == Some(false));
    }
    if chips >= CHIPS {
        let what = tr!("way.waste.what", percent = f0(100.0 * chips));
        let next = if out.iter().any(|w| saves(w, brep.volume)) {
            t("way.waste.fits")
        } else if metal {
            t("way.waste.none")
        } else {
            t("way.waste.none_soft")
        };
        out.push(OtherWay::new(
            "waste",
            what,
            &[next.to_string()],
            String::new(),
            &[],
        ));
    }
    Ok(out)
}
