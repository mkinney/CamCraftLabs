//! What a rating gives back: the reply of the `rate` entry (the same score, verdict, setups and
//! findings as the CLI's JSON) and the cells of the docked panel. Provenance: our own form; the
//! analysis is the machinability crate.

use crate::faces::{ScFace, label};
use machinability::Analysis;
use machinability::brep::Brep;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The most faces one finding's row selects (and names in its id).
pub const MAX_ROW_FACES: usize = 32;

/// A panel cell, as the host's `value` type holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Integer(i64),
}

/// Rule id to count, as `expected.json` and the CLI tests count them.
pub fn rule_counts(a: &Analysis) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    for f in &a.report.findings {
        *m.entry(f.rule_id.clone()).or_insert(0) += 1;
    }
    m
}

/// The reply of `rate`: the fields of the CLI's JSON that say what the part is like, with the
/// findings counted per rule and listed with the SolidCraft faces they mark.
pub fn reply(a: &Analysis, face_names: &[Vec<String>], bodies: &[String]) -> Value {
    let findings: Vec<Value> = a
        .report
        .findings
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!({"rule_id": f.rule_id, "severity": f.severity, "what": f.what,
                   "faces": face_names.get(i).cloned().unwrap_or_default()})
        })
        .collect();
    json!({
        "score": a.score,
        "verdict": a.verdict,
        "setups": a.setups,
        "setup_directions": a.setup_directions,
        "material": a.material,
        "material_factor": a.material_factor,
        "bodies": bodies,
        "rules": rule_counts(a),
        "finding_count": a.report.findings.len(),
        "findings": findings,
        "deductions": a.deductions,
    })
}

/// For each finding, the names of the faces it marks, and its row id: `<n>|<b>.<i>,...`, the
/// finding's number and the (body, `model.faces` index) of each face, at most
/// [`MAX_ROW_FACES`]. `matched[k]` is the SolidCraft face of the analysis face `k`.
pub fn rows(
    a: &Analysis,
    sc: &[ScFace],
    matched: &[Option<usize>],
    bodies: &[String],
) -> (Vec<Vec<String>>, Vec<String>) {
    let (mut names, mut ids) = (Vec::new(), Vec::new());
    for (n, f) in a.report.findings.iter().enumerate() {
        let faces: Vec<usize> = a
            .marks
            .get(n)
            .filter(|m| m.rule_id == f.rule_id)
            .map(|m| m.faces.clone())
            .unwrap_or_default();
        names.push(
            faces
                .iter()
                .map(|k| label(sc, bodies, matched.get(*k).copied().flatten(), *k))
                .collect(),
        );
        let picks: Vec<String> = faces
            .iter()
            .filter_map(|k| matched.get(*k).copied().flatten())
            .filter_map(|j| sc.get(j))
            .take(MAX_ROW_FACES)
            .map(|s| format!("{}.{}", s.body, s.index))
            .collect();
        ids.push(format!("{}|{}", n + 1, picks.join(",")));
    }
    (names, ids)
}

/// Reads a row id written by [`rows`] or by the list for a rule or a problem
/// (`r<n>|...`, `g<n>|...`, list.rs): the (body, face index) pairs to select.
pub fn parse_row(row: &str) -> Result<Vec<(usize, usize)>, String> {
    let bad = || format!("row `{row}` is not a finding of this panel; rate the design again");
    let (_, picks) = row.split_once('|').ok_or_else(bad)?;
    crate::list::kind(row).ok_or_else(bad)?;
    if picks.is_empty() {
        return Ok(Vec::new());
    }
    picks
        .split(',')
        .map(|p| {
            let (b, i) = p.split_once('.').ok_or_else(bad)?;
            Ok((b.parse().map_err(|_| bad())?, i.parse().map_err(|_| bad())?))
        })
        .collect()
}

/// The problems of a rating for the reply (CamCraftLabs#263, #309): each group of findings with
/// its rule, title, severity, number of places and the row id the panel gives it.
pub fn groups(m: &crate::list::Model) -> Value {
    let list: Vec<Value> = m
        .rules
        .iter()
        .flat_map(|r| {
            r.problems.iter().map(move |p| {
                json!({"rule_id": r.rule_id, "title": r.title, "severity": p.severity,
                       "count": p.count, "points": r.points, "row": p.id, "rule_row": r.id})
            })
        })
        .collect();
    Value::Array(list)
}

/// The panel's cells of a rating: the status and the rating at the top (`/summary`), the fix
/// area (`/fix`) and the findings list (`/findings`), each a table of one text column
/// (CamCraftLabs#309), and the list's model for later clicks.
pub fn cells(
    a: &Analysis,
    b: &Brep,
    bodies: &[String],
    ids: &[String],
    radius: f64,
) -> (Vec<(String, Cell)>, crate::list::Model) {
    let mut model = crate::list::model(a, ids, radius);
    model.rating = crate::panel::rating_lines(a, bodies, b.faces.len());
    let saved = crate::list::Saved {
        model,
        view: crate::list::View::default(),
        chosen: None,
        status: crate::rated::RATED.into(),
    };
    (screen(&saved), saved.model)
}

/// Every cell of the panel but the log, as `saved` keeps it: the status, the rating, the fix
/// area for the chosen row and the list as it is open. SolidCraft's `set-data` cannot take a
/// row away, so a click clears the panel and draws it all again from this.
pub fn screen(saved: &crate::list::Saved) -> Vec<(String, Cell)> {
    let m = &saved.model;
    let mut out = crate::panel::status(&saved.status);
    out.extend(crate::panel::summary_rows(&m.rating));
    out.extend(crate::panel::text_rows(
        "fix",
        &crate::list::chosen(m, saved.chosen.as_deref()),
    ));
    out.extend(crate::list::rows(m, &saved.view));
    out
}

/// The panel's height when SolidCraft first docks it, in points (CamCraftLabs#309: tall enough
/// for the findings list; SolidCraft 0.60.2 opens a panel 320 points tall without it, and takes
/// at most 1200). The user's own resizing wins afterwards.
pub const PANEL_HEIGHT: f64 = 720.0;

/// The panel's title.
pub const PANEL_TITLE: &str = "Machinability";

/// One node of the panel's layout, as plain constants: `panel_declarations` writes them as
/// JSON for plugin.json, and the component's `describe` copies them into the WIT records
/// without any JSON. SolidCraft calls `describe` before every entry of a panel plugin, the
/// `design.changed` listener's too, and the JSON way cost about 700,000 of the listener's fixed
/// 1,000,000 fuel in #389's mock harness (CamCraftLabs#384).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Widget {
    /// The children's node numbers.
    Group(&'static [u32]),
    /// (label, child node) per tab.
    Tabs(&'static [(&'static str, u32)]),
    /// (entry, label) per button.
    Toolbar(&'static [(&'static str, &'static str)]),
    /// A one-column table of text rows with the id `id`; a click calls `on_select`.
    Table {
        bind: &'static str,
        label: &'static str,
        on_select: Option<&'static str>,
    },
}

const fn table(bind: &'static str, label: &'static str) -> Widget {
    Widget::Table {
        bind,
        label,
        on_select: None,
    }
}

/// The panel's layout; node 0 is the root.
pub const LAYOUT: [Widget; 12] = [
    Widget::Group(&[1, 2, 3]),
    Widget::Toolbar(&crate::manifest::TOP_BUTTONS),
    table("/summary", "Machinability"),
    Widget::Tabs(&[("Findings", 4), ("Log", 9)]),
    Widget::Group(&[5, 6, 7, 8]),
    Widget::Toolbar(&crate::manifest::FIX_BUTTONS),
    // The hole and radius fixes (CamCraftLabs#312): each button fixes only rows of its own
    // rule; the fix area under them says which apply to the chosen row and what they do.
    Widget::Toolbar(&crate::manifest::HOLE_BUTTONS),
    table("/fix", "Fix"),
    Widget::Table {
        bind: "/findings",
        label: "Findings, most points first: click one",
        on_select: Some("show"),
    },
    Widget::Group(&[10, 11]),
    Widget::Toolbar(&crate::manifest::LOG_BUTTONS),
    table("/log", "Last runs, newest first"),
];

/// The panel's declarations, as `runtime.ui` in plugin.json holds them. The component's
/// `ui-provider.describe` returns the same (the host checks that the two agree; the opening
/// height is a manifest hint the WIT records do not carry).
///
/// Every table has one text column: SolidCraft 0.60.2 gives each column the same width and cuts
/// a cell's text at its edge (CamCraftLabs#309). At the top: the buttons for the whole design,
/// then the status and the rating; under them two tabs, the findings with the fix buttons for
/// the chosen row above them, and the run log. A table SolidCraft draws above another one scrolls
/// in what the later one leaves, so each tab holds one long table, last.
pub fn panel_declarations() -> Value {
    let nodes: Vec<Value> = LAYOUT
        .iter()
        .map(|w| match w {
            Widget::Group(children) => json!({"widget": {"group": children}}),
            Widget::Tabs(tabs) => json!({"widget": {"tabs": tabs
                .iter()
                .map(|(label, child)| json!({"label": label, "child": child}))
                .collect::<Vec<_>>()}}),
            Widget::Toolbar(buttons) => json!({"widget": {"toolbar": buttons
                .iter()
                .map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}))
                .collect::<Vec<_>>()}}),
            Widget::Table {
                bind,
                label,
                on_select,
            } => json!({"widget": {"table": {"bind": bind, "row_id": "id",
                "columns": [{"key": "text", "label": label, "unit": null}],
                "select": if on_select.is_none() { "none" } else { "single" },
                "on_select": on_select, "on_edit": null}}}),
        })
        .collect();
    let mut panel = Map::new();
    panel.insert("id".into(), json!(crate::options::PANEL));
    panel.insert("title".into(), json!(PANEL_TITLE));
    panel.insert("zones".into(), json!(["right", "bottom"]));
    panel.insert("default_height".into(), json!(PANEL_HEIGHT));
    panel.insert("layout".into(), json!({"root": 0, "nodes": nodes}));
    json!({"ui_version": 1, "panels": [Value::Object(panel)], "workspaces": []})
}
