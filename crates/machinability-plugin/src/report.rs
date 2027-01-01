//! What a rating gives back: the reply of the `rate` entry (the same score, verdict, setups and
//! findings as the CLI's JSON) and the cells of the docked panel. Provenance: our own form; the
//! analysis is the machinability crate.

use crate::faces::{ScFace, label};
use crate::text::{t, tf};
use machinability::Analysis;
use machinability::brep::Brep;
use plugin_panel::{SAY_ALL, SAY_FIX, say_rows, table};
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
        // null, as `setups`, for a part with a face that could not be read (CamCraftLabs#1630).
        "score": a.score,
        "verdict": a.verdict,
        "setups": a.setups,
        "unread": a.unread,
        "setup_directions": a.setup_directions,
        "material": a.material,
        "material_factor": a.material_factor,
        "bodies": bodies,
        "rules": rule_counts(a),
        "finding_count": a.report.findings.len(),
        "findings": findings,
        // Always there, so that no finding is not read as nothing to say (CamCraftLabs#1618).
        "not_measured": a.not_measured,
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

/// The panel's cells of a rating: the answer at the top (`/summary`), the step (`/step`), the list
/// (`/findings`, CamCraftLabs#1415) and the status (`/status`), and the list's model for later clicks.
pub fn cells(
    a: &Analysis,
    b: &Brep,
    bodies: &[String],
    ids: &[String],
    radius: f64,
) -> (Vec<(String, Cell)>, crate::list::Model) {
    let mut model = crate::list::model(a, ids, radius);
    model.rating = crate::panel::rating_lines(a, bodies, b.faces.len());
    let saved = crate::list::Saved::new(model, t("status.rated"));
    (screen(&saved), saved.model)
}

/// Every cell of the panel but the log, as `saved` keeps it: the answer, the status, the step and the
/// list. SolidCraft's `set-data` cannot take a row away, so a
/// click clears the panel and draws it all again from this, in the language of `saved`.
pub fn screen(saved: &crate::list::Saved) -> Vec<(String, Cell)> {
    machinability::text::with_language(&saved.language, || all_cells(saved))
}

fn all_cells(saved: &crate::list::Saved) -> Vec<(String, Cell)> {
    let m = &saved.model;
    let mut out = crate::panel::status(&saved.status);
    out.extend(crate::steps::cells(saved));
    out.extend(crate::overview::rows(saved));
    out.extend(say_rows(SAY_FIX, &[crate::steps::say(m)], 0));
    out.extend(say_rows(SAY_ALL, &crate::fixarea::say(saved), 0));
    out.extend(crate::make_it::page(m));
    // Each button that can work now is on, the others are grey.
    out.extend(crate::on::rows(saved));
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

/// The panel before the first check, and of a design without one: each tab says what to do, so each
/// grey button beside it has its reason. **Make it** works then: its run checks the design first.
pub fn first(status: &str) -> Vec<(String, Cell)> {
    let mut out = crate::panel::status(status);
    out.extend(crate::steps::top_rows(&crate::steps::unchecked()));
    for table in ["step", "findings"] {
        out.extend(plugin_panel::text_rows(table, &[t("panel.first").into()]));
    }
    out.extend(say_first());
    out.extend(crate::make_it::rows(None));
    out.extend(plugin_panel::switch::cells(
        [crate::make_it::ASK_ENTRY],
        true,
    ));
    out
}

/// The panel before the first check, with the saved log in its Log tab (CamCraftLabs#1505): a
/// restart does not empty the log, so the tab stands as after a run.
pub fn first_with_log(status: &str, log: &[String]) -> Vec<(String, Cell)> {
    let mut cells = first(status);
    cells.extend(crate::runlog::rows(log));
    cells
}

/// The lines about the buttons while the panel has no check: that is why they are grey.
pub fn say_first() -> Vec<(String, Cell)> {
    let say = |bind| say_rows(bind, &[t("step.press")], 0);
    [SAY_FIX, SAY_ALL].into_iter().flat_map(say).collect()
}

/// The panel's layout as plain constants ([`Widget`], shared with the moldability panel):
/// `panel_declarations` writes them as JSON for plugin.json, and the component's `describe`
/// copies them into the WIT records without any JSON (CamCraftLabs#384). Node 0 is the root.
/// Each label is a text id; the declarations look it up (text.rs). The panel of the workspace is about
/// 250 points wide, so no row has more buttons than fit in it, and the list above the tabs always has
/// two rows, so the tabs never move under the mouse. The status stands right under the buttons of each
/// tab, and then what they do now or why they are grey: that is in sight there, however far the table
/// below is scrolled (CamCraftLabs#1498).
pub const LAYOUT: [Widget; 24] = [
    Widget::Group(&[1, 2, 3]),
    Widget::Toolbar(&crate::manifest::TOP_BUTTONS),
    Widget::List { bind: "/summary" },
    Widget::Tabs(&[
        ("panel.tab.fix", 4),
        ("panel.tab.all", 10),
        ("panel.tab.make_it", 17),
        ("panel.tab.log", 21),
    ]),
    // One step at a time (CamCraftLabs#1386).
    Widget::Group(&[5, 6, 7, 8, 9]),
    Widget::Switched(&crate::manifest::STEP_FIX),
    Widget::Switched(&crate::manifest::STEP_BUTTONS),
    STATUS,
    Widget::List { bind: "/say-fix" },
    table("/step", "panel.step"),
    // Everything the rating found, with the fixes of the chosen line and of the part.
    Widget::Group(&[11, 12, 13, 14, 15, 16]),
    Widget::Switched(&crate::manifest::FIX_BUTTONS),
    Widget::Switched(&crate::manifest::PART_BUTTONS),
    Widget::Switched(&crate::manifest::SIDE_BUTTONS),
    STATUS,
    Widget::List { bind: "/say-all" },
    Widget::Table {
        bind: "/findings",
        label: "panel.list",
        on_select: Some("show"),
    },
    // The Make it page (CamCraftLabs#1295): a click on a line opens its why.
    Widget::Group(&[18, 19, 20]),
    Widget::Switched(&crate::manifest::MAKE_BUTTONS),
    STATUS,
    Widget::Table {
        bind: "/make",
        label: "panel.make_it",
        on_select: Some("show"),
    },
    // Its file is in the ribbon.
    Widget::Group(&[22, 23]),
    STATUS,
    table("/log", "panel.log"),
];

/// The status, in each tab.
const STATUS: Widget = Widget::List { bind: "/status" };

/// The panel's declarations, as `runtime.ui` in plugin.json holds them. The component's
/// `ui-provider.describe` returns the same (the host checks that the two agree; the opening
/// height is a manifest hint the WIT records do not carry).
///
/// Every table has one text column: SolidCraft gives each column the same width and cuts a cell's text at
/// its edge (CamCraftLabs#309). At the top: Check part and Settings, then the answer and the counts;
/// under them four tabs (CamCraftLabs#1386): one step at a time, everything the rating found with its
/// buttons, the Make it page, and the run log.
pub fn panel_declarations() -> Value {
    plugin_panel::declarations(
        crate::options::PANEL,
        PANEL_TITLE,
        PANEL_HEIGHT,
        &LAYOUT,
        &crate::manifest::WORKSPACES,
        t,
    )
}
