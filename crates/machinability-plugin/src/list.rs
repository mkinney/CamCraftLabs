//! The panel's findings list (CamCraftLabs#309): one row per rule with its title, places and
//! points, sorted by points (the deductions of the page), under it one row per problem (the
//! groups of CamCraftLabs#263) with the page's severity words, and under an opened problem one
//! row per place. A click on a problem opens it; a click on a rule shows only that rule's
//! findings, until **Show all**. SolidCraft 0.60.2 tables indent a row by its `indent` cell.
//! The list is kept in the work folder (`model_file`) so that a click can draw it again without
//! rating the design again. overview.rs draws it.
//! Provenance: our own layout of the machinability crate's groups and deductions.

use crate::panel::{severity_id, short_place};
use crate::text::{severity, t, tf, tn};
use machinability::Analysis;
use serde::{Deserialize, Serialize};

/// The rule the panel's fix buttons can round (CamCraftLabs#264).
pub const FIXABLE: &str = machinability::fix::SHARP_CORNER;
pub use crate::clean::{CHECKS_ROW, INFO_ROW, is_info_row, none_found};
pub use crate::fixarea::chosen;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub id: String,
    pub severity: String,
    pub count: usize,
    pub measured: Option<String>,
    pub places: Vec<Place>,
    /// The finding numbers (from 1) of the problem: exactly the group of CamCraftLabs#263, so
    /// that a fix of the problem rounds the places its row counts and no others.
    #[serde(default)]
    pub findings: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub rule_id: String,
    pub title: String,
    pub count: usize,
    pub points: f64,
    pub problems: Vec<Problem>,
}

/// What the list shows, the fix radius of the rating's settings and the rating's rows above the
/// list (panel::rating_lines).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub rules: Vec<Rule>,
    pub radius: f64,
    #[serde(default)]
    pub rating: Vec<String>,
    /// What the hole and radius buttons do on each finding that has them (CamCraftLabs#312).
    #[serde(default)]
    pub fixes: Vec<FixLines>,
    /// The checks that ran (the analysis's `checks`), listed under a clean rating (CamCraftLabs#337).
    #[serde(default)]
    pub checks: Vec<String>,
    /// The Make it page, once it was asked for (CamCraftLabs#1295); a new rating drops it.
    #[serde(default)]
    pub make_it: Option<crate::make_it::Tab>,
    /// The steps of the tab Fix (CamCraftLabs#1386); a panel of an older version has none.
    #[serde(default)]
    pub steps: Option<crate::steps::Steps>,
    /// The lines of the list, one for each rule (CamCraftLabs#1415); a panel of an older version has
    /// none, and overview.rs makes them from its rules.
    #[serde(default)]
    pub overview: Vec<plugin_panel::overview::Line>,
    /// Which fixes can work (on.rs); a panel of an older version has none.
    #[serde(default)]
    pub on: Option<crate::on::On>,
    /// The other sides of a part that cannot be made from the top (other_sides.rs, CamCraftLabs#1642).
    #[serde(default)]
    pub sides: crate::other_sides::Sides,
    /// The side that a click chose for the check, which a fix looks from too; none when the check was from
    /// those of the settings and the design's intent.
    #[serde(default)]
    pub directions: Option<String>,
}

/// The hole and radius fixes of one finding (number from 1), one line each: what the button
/// does, or why it cannot here (fixmore::fix_lines).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixLines {
    pub finding: usize,
    pub lines: Vec<String>,
    /// The corner relief goes before the round here (CamCraftLabs#1285).
    #[serde(default)]
    pub first: bool,
}

/// What the work folder keeps of a design's panel (`model_file`): the list, what is open in it,
/// the row clicked last and the status line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub model: Model,
    /// The language that it was made in: it is drawn in that one, whatever the Settings say by then
    /// (CamCraftLabs#1504).
    #[serde(default = "crate::language::english")]
    pub language: String,
    #[serde(default)]
    pub view: View,
    #[serde(default)]
    pub chosen: Option<String>,
    #[serde(default)]
    pub status: String,
    /// The line of the jaws that **Show jaws** drew last: a `status` with that text is true only while they
    /// are there (jaws_line.rs, CamCraftLabs#1546).
    #[serde(default)]
    pub jaws: Option<crate::jaws_line::JawsLine>,
    /// Which way to fix the chosen row **Fix chosen** takes (ways.rs).
    #[serde(default)]
    pub way: usize,
}

impl Saved {
    /// The panel of a rating: nothing chosen and nothing open.
    pub fn new(model: Model, status: impl Into<String>) -> Saved {
        Saved {
            model,
            language: crate::text::language().into(),
            view: View::default(),
            chosen: None,
            status: status.into(),
            jaws: None,
            way: 0,
        }
    }
}

/// Which part of the list is open: one rule only (a rule row clicked), one problem opened.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub only: Option<String>,
    pub open: Option<String>,
    /// Every rule with its problems (**Show all**, CamCraftLabs#1415).
    #[serde(default)]
    pub all: bool,
}

/// The work-folder file that keeps the list of the design `document_id`: one file per open design,
/// named by a hash of its id (SolidCraft's ids are opaque strings).
pub fn model_file(document_id: &str) -> String {
    format!("machinability-panel-{:016x}.json", fnv(document_id))
}

/// The FNV-1a hash of nothing, 64 bit.
pub const FNV: u64 = 0xcbf2_9ce4_8422_2325;

/// The FNV-1a hash of `text`, 64 bit.
pub fn fnv(text: &str) -> u64 {
    fnv_on(FNV, text.as_bytes())
}

/// The FNV-1a hash `hash` with `bytes` after what it has.
pub fn fnv_on(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The row id of a rule or problem: its kind, the number of its first finding and the faces of
/// its findings, at most [`crate::report::MAX_ROW_FACES`] (the form of a finding's row id).
fn group_id(kind: char, numbers: &[usize], ids: &[String]) -> String {
    let first = numbers.first().map_or(0, |n| n + 1);
    let faces: Vec<&str> = numbers
        .iter()
        .filter_map(|&n| ids.get(n))
        .filter_map(|id| id.split_once('|').map(|(_, f)| f))
        .flat_map(|f| f.split(','))
        .filter(|f| !f.is_empty())
        .take(crate::report::MAX_ROW_FACES)
        .collect();
    format!("{kind}{first}|{}", faces.join(","))
}

/// The list of a rating; `ids` are the findings' row ids (report::rows).
pub fn model(a: &Analysis, ids: &[String], radius: f64) -> Model {
    let mut rules: Vec<Rule> = Vec::new();
    for g in &a.groups {
        let places = g
            .findings
            .iter()
            .filter_map(|&n| {
                let f = a.report.findings.get(n)?;
                let detail = f.location.detail.clone().unwrap_or_default();
                Some(Place {
                    id: ids.get(n).cloned().unwrap_or_default(),
                    text: format!("{}. {}", n + 1, short_place(&detail)),
                })
            })
            .collect();
        let problem = Problem {
            id: group_id('g', &g.findings, ids),
            severity: severity(&severity_id(&g.severity)).to_string(),
            count: g.count,
            measured: g.measured.clone(),
            places,
            findings: g.findings.iter().map(|n| n + 1).collect(),
        };
        match rules.iter_mut().find(|r| r.rule_id == g.rule_id) {
            Some(r) => {
                r.count += g.count;
                r.problems.push(problem);
            }
            None => rules.push(Rule {
                id: String::new(),
                rule_id: g.rule_id.clone(),
                title: g.title.clone(),
                count: g.count,
                points: a
                    .deductions
                    .iter()
                    .find(|d| d.rule_id == g.rule_id)
                    .map_or(0.0, |d| d.points),
                problems: vec![problem],
            }),
        }
    }
    for r in &mut rules {
        let numbers: Vec<usize> = a
            .groups
            .iter()
            .filter(|g| g.rule_id == r.rule_id)
            .flat_map(|g| g.findings.iter().copied())
            .collect();
        r.id = group_id('r', &numbers, ids);
    }
    // Most points first, as the page's deductions (CamCraftLabs#309).
    rules.sort_by(|x, y| y.points.total_cmp(&x.points));
    Model {
        rules,
        radius,
        rating: Vec::new(),
        fixes: Vec::new(),
        checks: a.checks.clone(),
        make_it: None,
        steps: None,
        overview: Vec::new(),
        on: None,
        sides: crate::other_sides::Sides::default(),
        directions: None,
    }
}

fn places(n: usize) -> String {
    tn(("row.places.one", "row.places.other"), n, &[])
}

/// What an opened rule costs in the score: "72 places, -12 points".
pub fn cost_text(r: &Rule) -> Option<String> {
    let points = crate::panel::mm(r.points);
    let cost = || tf("row.points", &[("points", &points)]);
    (r.points > 0.0).then(|| format!("{}{}", places(r.count), cost()))
}

/// The text of a problem's row: "Cannot be made as designed: 72 places".
pub fn problem_text(p: &Problem) -> String {
    let measured = p
        .measured
        .as_ref()
        .map(|m| format!(" ({m})"))
        .unwrap_or_default();
    format!("{}: {}{measured}", p.severity, places(p.count))
}

/// A saved panel as the work folder keeps it (`model_file`). An empty file is no panel (a
/// version before 0.8 emptied the file of a design whose rating it no longer kept); a file that does not
/// read says so, so that a click tells the user to rate again instead of doing nothing.
pub fn parse_saved(bytes: &[u8]) -> Result<Option<Saved>, String> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    serde_json::from_slice(bytes)
        .map(Some)
        .map_err(|e| tf("status.saved_unreadable", &[("reason", &e)]))
}

/// The finding numbers of the problem that `row` (a problem row or one of its places) is in,
/// as its row counts them; `None` for a rule row, an unknown row or a list saved before the
/// numbers were kept.
pub fn problem_numbers(m: &Model, row: &str) -> Option<Vec<usize>> {
    match find(m, row)? {
        (_, Some(p)) if !p.findings.is_empty() => Some(p.findings.clone()),
        _ => None,
    }
}

/// What a row id names: a rule (`r`), a problem (`g`) or one finding, and the finding number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rule,
    Problem,
    Finding,
}

/// The kind and the first finding number of a row id.
pub fn kind(row: &str) -> Option<(Kind, usize)> {
    let (head, _) = row.split_once('|')?;
    let (k, n) = match head.chars().next()? {
        'r' => (Kind::Rule, &head[1..]),
        'g' => (Kind::Problem, &head[1..]),
        _ => (Kind::Finding, head),
    };
    n.parse::<usize>().ok().filter(|n| *n > 0).map(|n| (k, n))
}

pub(crate) fn find<'a>(m: &'a Model, row: &str) -> Option<(&'a Rule, Option<&'a Problem>)> {
    for r in &m.rules {
        if r.id == row {
            return Some((r, None));
        }
        for p in &r.problems {
            if p.id == row || p.places.iter().any(|pl| pl.id == row) {
                return Some((r, Some(p)));
            }
        }
    }
    None
}

/// The status after a click on a row (CamCraftLabs#309: faces on the far side are hard to see).
/// SolidCraft 0.60.2 applies only `view.fit` and `view.home` after a plugin run (its
/// `docs/plugins.md`, "View commands"), so the plugin frames the faces and says where the
/// see-through style is: SolidCraft's own **Visual Style** command (`view.visual_style`).
pub fn shown_status(selected: bool) -> &'static str {
    if selected {
        t("status.selected")
    } else {
        t("status.no_faces")
    }
}

/// The rule id of the row `row` of the list.
pub fn rule_of<'a>(m: &'a Model, row: &str) -> Option<&'a str> {
    find(m, row).map(|(r, _)| r.rule_id.as_str())
}

/// The view after a click on `row`: a rule shows only its own findings; a problem opens (and a
/// second click closes it); a place keeps the view.
pub fn clicked(m: &Model, view: &View, row: &str) -> View {
    match kind(row) {
        // The checks of a clean rating open and close as a problem's places (CamCraftLabs#337).
        _ if row == CHECKS_ROW => View {
            only: None,
            open: (view.open.as_deref() != Some(row)).then(|| row.to_string()),
            ..view.clone()
        },
        Some((Kind::Rule, _)) => {
            let only = find(m, row).map(|(r, _)| r.rule_id.clone());
            View {
                only,
                open: None,
                all: false,
            }
        }
        Some((Kind::Problem, _)) => {
            let open = view.open.as_deref() != Some(row);
            View {
                open: open.then(|| row.to_string()),
                ..view.clone()
            }
        }
        _ => view.clone(),
    }
}
