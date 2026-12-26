//! What a rating gives back: the reply of the `rate` entry (the same score, verdict, setups and
//! findings as the CLI's JSON) and the cells of the docked panel. Provenance: our own form; the
//! analysis is the machinability crate.

use crate::faces::{ScFace, label};
use crate::text::{t, tf};
use machinability::Analysis;
use machinability::brep::Brep;
use plugin_panel::table;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The most faces one finding's row selects (and names in its id).
pub const MAX_ROW_FACES: usize = 32;

/// A panel cell and a layout node, from the layout shared with the moldability panel
/// (CamCraftLabs#575).
pub use plugin_panel::{Cell, Widget};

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
    // Another way to make the part (CamCraftLabs#1296), the best first; none when milling is right.
    let other_ways: Vec<Value> = a
        .other_ways
        .iter()
        .map(|w| {
            json!({"id": w.id, "text": w.text(), "tools": w.tools, "have": w.have,
                   "size": w.size})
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
        "other_ways": other_ways,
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
    let bad = || tf("error.row", &[("row", &row)]);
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

/// The panel's cells of a rating: the answer and the status at the top (`/summary`), the step
/// (`/step`), the overview of four columns (`/overview`) and the details of its chosen row
/// (`/findings`, CamCraftLabs#1415), and the list's model for later clicks.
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
        status: t("status.rated").into(),
    };
    (screen(&saved), saved.model)
}

/// Every cell of the panel but the log, as `saved` keeps it: the answer, the status, the step, the
/// overview and the details of the chosen row. SolidCraft's `set-data` cannot take a row away, so a
/// click clears the panel and draws it all again from this.
pub fn screen(saved: &crate::list::Saved) -> Vec<(String, Cell)> {
    let m = &saved.model;
    let mut out = crate::panel::status(&saved.status);
    out.extend(crate::steps::cells(saved));
    out.extend(crate::overview::rows(m));
    out.extend(crate::details::rows(saved));
    out.extend(crate::make_it::rows(m.make_it.as_ref()));
    out
}

/// The panel's height when SolidCraft first docks it, in points (CamCraftLabs#309: tall enough
/// for the findings list; SolidCraft 0.60.2 opens a panel 320 points tall without it, and takes
/// at most 1200). The user's own resizing wins afterwards.
pub const PANEL_HEIGHT: f64 = 720.0;

/// The text id of the panel's title. SolidCraft's header puts the plugin's name before it
/// (`Plugin · Machinability · <title>`), so it is not the name again, and it differs from the
/// Moldability panel's title when both plugins share one dock (CamCraftLabs#563).
pub const PANEL_TITLE: &str = "panel.title";

/// The columns of the overview: the key (`plugin_panel::overview::KEYS`) and the text id.
const COLUMNS: [(&str, &str); 4] = [
    ("problem", "panel.column.problem"),
    ("where", "panel.column.where"),
    ("bad", "panel.column.bad"),
    ("fix", "panel.column.fix"),
];

/// The panel's layout as plain constants ([`Widget`], shared with the moldability panel):
/// `panel_declarations` writes them as JSON for plugin.json, and the component's `describe`
/// copies them into the WIT records without any JSON (CamCraftLabs#384). Node 0 is the root.
/// Each label is a text id; the declarations look it up (text.rs).
pub const LAYOUT: [Widget; 20] = [
    Widget::Group(&[1, 2, 3]),
    Widget::Toolbar(&crate::manifest::TOP_BUTTONS),
    table("/summary", "panel.summary"),
    Widget::Tabs(&[
        ("panel.tab.fix", 4),
        ("panel.tab.all", 8),
        ("panel.tab.make_it", 14),
        ("panel.tab.log", 17),
    ]),
    // One step at a time (CamCraftLabs#1386).
    Widget::Group(&[5, 6, 7]),
    table("/step", "panel.step"),
    Widget::Toolbar(&crate::manifest::STEP_FIX),
    Widget::Toolbar(&crate::manifest::STEP_BUTTONS),
    // Everything the rating found, with every button of its own.
    Widget::Group(&[9, 10, 11, 12, 13]),
    Widget::Toolbar(&crate::manifest::PART_BUTTONS),
    Widget::Toolbar(&crate::manifest::FIX_BUTTONS),
    // The hole and radius fixes (CamCraftLabs#312): each button fixes only rows of its own
    // rule; the details under them say which apply to the chosen row and what they do.
    Widget::Toolbar(&crate::manifest::HOLE_BUTTONS),
    // One line for each kind of problem, and the details of the chosen one (CamCraftLabs#1415).
    Widget::Columns {
        bind: "/overview",
        columns: &COLUMNS,
        on_select: Some("show"),
    },
    Widget::Table {
        bind: "/findings",
        label: "panel.details",
        on_select: Some("show"),
    },
    // The Make it page (CamCraftLabs#1295): a click on a line opens its why.
    Widget::Group(&[15, 16]),
    Widget::Toolbar(&crate::manifest::MAKE_BUTTONS),
    Widget::Table {
        bind: "/make",
        label: "panel.make_it",
        on_select: Some("show"),
    },
    Widget::Group(&[18, 19]),
    Widget::Toolbar(&crate::manifest::LOG_BUTTONS),
    table("/log", "panel.log"),
];

/// The panel's declarations, as `runtime.ui` in plugin.json holds them. The component's
/// `ui-provider.describe` returns the same (the host checks that the two agree; the opening
/// height is a manifest hint the WIT records do not carry).
///
/// Every table but the overview has one text column: SolidCraft 0.60.2 gives each column the same
/// width and cuts a cell's text at its edge (CamCraftLabs#309). At the top: Check part and Settings, then the
/// answer, the counts and the status; under them four tabs (CamCraftLabs#1386): one step at a time,
/// everything the rating found with its buttons, the Make it page, and the run log. A table SolidCraft draws above another one scrolls
/// in what the later one leaves, so each tab holds one long table, last.
pub fn panel_declarations() -> Value {
    plugin_panel::declarations(crate::options::PANEL, PANEL_TITLE, PANEL_HEIGHT, &LAYOUT, t)
}
