//! The ways to hold each setup of the plan (CamCraftLabs#1084): the table of holding methods in
//! data/machinability/hold-ways.json, its check, and the ways in words; `holdgeo` matches the rows
//! against the geometry of each setup and the vise width setting. The advice is information, not a finding:
//! the score does not change, and it never says the part will hold - it says what to try and what
//! to check.
//! Provenance: the table's rows name their sources (books and pages, in our own words); the
//! order of the ways is our own (docs/decisions/1084-hold-ways.md).

use crate::brep::Brep;
use crate::data_texts;
use crate::geom::Mesh;
use crate::hints::Hint;
use crate::holdgeo::{self, Facts};
use crate::plan;
use crate::settings::Settings;
use crate::text::tr;
use serde::{Deserialize, Serialize};

const TABLE: &str = include_str!("../../../data/machinability/hold-ways.json");

/// The most ways one setup is offered: the best, and one or two others.
pub const MAX: usize = 3;

/// The conditions a row waits for; `holdgeo::offer` says when each one is met.
pub const CONDITIONS: &[&str] = &[
    VISE_PAIR,
    STEP_JAWS,
    V_JAW,
    CHUCK_COLLET,
    TAPE_GLUE_VACUUM,
    TOE_CLAMPS,
    OWN_HOLES,
    PLATE_CLAMPS,
    RAW_STOCK,
    SOFT_JAWS,
    STOCK_LEFT,
    TABS_FRAME,
];
pub const VISE_PAIR: &str = "vise_pair";
pub const STEP_JAWS: &str = "step_jaws";
pub const V_JAW: &str = "v_jaw";
pub const CHUCK_COLLET: &str = "chuck_collet";
pub const TAPE_GLUE_VACUUM: &str = "tape_glue_vacuum";
pub const TOE_CLAMPS: &str = "toe_clamps";
pub const OWN_HOLES: &str = "own_holes";
pub const PLATE_CLAMPS: &str = "plate_clamps";
pub const RAW_STOCK: &str = "raw_stock";
pub const SOFT_JAWS: &str = "soft_jaws";
pub const STOCK_LEFT: &str = "stock_left";
pub const TABS_FRAME: &str = "tabs_frame";

/// One row of the table (data/machinability/hold-ways.json).
#[derive(Debug, Deserialize)]
pub struct Row {
    pub id: String,
    pub name: String,
    /// The condition of the geometry this row waits for (one of [`CONDITIONS`]).
    pub when: String,
    /// When the way suits, in general words (the table's own text).
    pub suits: String,
    /// The one thing to watch (the table's own text).
    pub watch: String,
    /// One book or more, separated by `"; "`; a web source names its URL.
    pub source: String,
    pub source_checked: bool,
    /// The page of each book in `source`, in the same order, as printed in the book; for a web
    /// source the item and the date it was read. Empty until the pages are checked.
    #[serde(default)]
    pub pages: Vec<String>,
}

impl Row {
    fn books(&self) -> Vec<&str> {
        self.source.split("; ").map(str::trim).collect()
    }

    /// A source of this form is our own rule and cites no book (as in rules.rs).
    fn is_own(&self) -> bool {
        self.source.starts_with("Own rule")
    }
}

/// The ways to hold one setup, as the panel and the report show it.
#[derive(Debug, Clone, Serialize)]
pub struct Way {
    pub id: String,
    pub name: String,
    /// Why it suits this part in this setup, in our words from the geometry.
    pub reason: String,
    /// The one thing to watch (the row's `watch`).
    pub watch: String,
}

#[derive(Debug, Deserialize)]
struct Table {
    ways: Vec<Row>,
}

/// The rows of the table, in the order the advice offers them.
pub fn rows() -> Result<Vec<Row>, String> {
    let t: Table = data_texts::parse(&data_texts::HOLD_WAYS, "", TABLE)
        .map_err(|e| tr!("data.holdways", error = e))?;
    Ok(t.ways)
}

/// Problems with the table like `rules::check_sources`: a unique id and a known condition per
/// row, and a source per row whose pages line up with its books when it is checked.
pub fn check(rows: &[Row]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for r in rows {
        let id = r.id.trim();
        if id.is_empty() {
            out.push(tr!("holdways.check.empty_id"));
            continue;
        }
        if seen.contains(&id) {
            out.push(tr!("holdways.check.twice", id = id));
        }
        seen.push(id);
        if r.name.trim().is_empty() || r.suits.trim().is_empty() || r.watch.trim().is_empty() {
            out.push(tr!("holdways.check.fields", id = id));
        }
        if !CONDITIONS.contains(&r.when.as_str()) {
            out.push(tr!("holdways.check.when", id = id, condition = &r.when));
        }
        if r.source.trim().is_empty() {
            out.push(tr!("holdways.check.no_source", id = id));
            continue;
        }
        if r.is_own() {
            if !r.pages.is_empty() {
                out.push(tr!("holdways.check.own_pages", id = id));
            }
            continue;
        }
        let books = r.books().len();
        if r.pages.iter().any(|p| p.trim().is_empty()) {
            out.push(tr!("holdways.check.empty_page", id = id));
        }
        if r.source_checked && r.pages.len() != books {
            out.push(tr!(
                "holdways.check.checked_pages",
                id = id,
                pages = r.pages.len(),
                books = books
            ));
        } else if !r.pages.is_empty() && r.pages.len() != books {
            out.push(tr!(
                "holdways.check.pages",
                id = id,
                pages = r.pages.len(),
                books = books
            ));
        }
    }
    out
}

/// The ways to hold each setup of `plan`, best first, at most [`MAX`] each.
pub fn advices(
    brep: &Brep,
    mesh: &Mesh,
    plan: &[plan::Setup],
    s: &Settings,
) -> Result<Vec<Vec<Way>>, String> {
    let rows = rows()?;
    let problems = check(&rows);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    Ok(plan
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let facts = holdgeo::facts(brep, mesh, plan.split_at(i), p, s);
            ways_for(&facts, s, &rows)
        })
        .collect())
}

fn ways_for(f: &Facts, s: &Settings, rows: &[Row]) -> Vec<Way> {
    let mut matched: Vec<(&Row, String)> = rows
        .iter()
        .filter_map(|row| Some((row, holdgeo::offer(&row.when, s, f)?)))
        .collect();
    // Round stock is held round first: a bar standing with its axis along the tool goes to the
    // chuck first, one lying across it to the V jaws first.
    if let Some(r) = &f.round {
        matched.sort_by_key(|(row, _)| rank(&row.when, r.standing));
    }
    matched
        .into_iter()
        .take(MAX)
        .map(|(row, reason)| Way {
            id: row.id.clone(),
            name: row.name.clone(),
            reason,
            watch: row.watch.clone(),
        })
        .collect()
}

/// The order of the round ways among themselves: 0 first, 2 after them the rest of the table.
fn rank(when: &str, standing: bool) -> usize {
    match (when, standing) {
        (CHUCK_COLLET, true) | (V_JAW, false) => 0,
        (CHUCK_COLLET, false) | (V_JAW, true) => 1,
        _ => 2,
    }
}

/// The plan of the text report, one line per setup (CamCraftLabs#336): `setup top: cuts face 0;
/// held in a vise on faces 1 and 3`, and under it the ways to hold it and the hints for the work
/// (CamCraftLabs#1290; the ones over `hints::SHOWN` with `all`).
pub fn plan_lines(
    plan: &[plan::Setup],
    ways: &[Vec<Way>],
    hints: &[Vec<Hint>],
    all: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    for ((p, ways), hints) in plan.iter().zip(ways).zip(hints) {
        out.push(tr!("report.setup", setup = plan::setup_text(p)));
        if !ways.is_empty() {
            out.push(tr!("holdways.line", ways = lines(ways)));
        }
        out.extend(crate::hints::report_line(hints, all));
    }
    out
}

/// One way as the panel and the report show it: `name (reason; watch: ...)`.
pub fn way_line(w: &Way) -> String {
    tr!(
        "holdways.way",
        name = &w.name,
        reason = &w.reason,
        watch = &w.watch
    )
}

/// The ways of one setup in words: the best first, the others after `; or `.
pub fn lines(ways: &[Way]) -> String {
    let sep = tr!("holdways.or");
    ways.iter().map(way_line).collect::<Vec<_>>().join(&sep)
}

/// The same; a setup with no way gets the line of the plan, which names what is missing (a larger
/// vise, a face to sit on).
pub fn lines_or_plan(p: &plan::Setup, ways: &[Way]) -> String {
    match ways {
        [] => plan::hold_text(&p.hold),
        ways => lines(ways),
    }
}

/// One line of the panel: `hold top: ...`.
pub fn panel_line(p: &plan::Setup, ways: &[Way]) -> String {
    let ways = lines_or_plan(p, ways);
    tr!("holdways.panel", side = &p.side, ways = ways)
}
