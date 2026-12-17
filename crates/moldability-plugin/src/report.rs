//! The reply of `check` and the docked panel: the check's settings and nominal wall, then each
//! finding in short rows (severity and what, where, the first fix), most serious first as the
//! check sorts them. A click on any row of a finding selects its faces. The panel's text helpers
//! (rows that fit the panel's width, the status rows, the severity words) are the machinability
//! plugin's, so the two panels read alike.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use machinability_plugin::faces::{self, ScFace};
use machinability_plugin::panel::{self, WIDTH};
use machinability_plugin::report::{Cell, Widget};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The most faces one finding's row selects (and names in its id).
pub const MAX_ROW_FACES: usize = 32;
/// The most panel rows of a finding's "what", "where" and first fix sentences. A sentence of
/// usual length is shown whole (CamCraftLabs#564); the limit only stops a list of hundreds of
/// faces from filling the panel. The reply has the whole text.
pub const SENTENCE_ROWS: usize = 8;
/// The panel's title. SolidCraft's header puts the plugin's name before it, so it is not the
/// name again (CamCraftLabs#564).
pub const PANEL_TITLE: &str = "Check results";
/// The rows of a status drawn over the panel without clearing it (a click, the listener): each
/// such status fills them all, so none leaves a row of a longer one before it.
pub const LATER_STATUS_ROWS: usize = 2;
/// The status after a click on a finding.
pub const CLICKED: &str =
    "Selected the faces of the finding. Click another one, or press Check again.";
/// The row id of the "no problems" sentence, which names no faces.
pub const NONE_ROW: &str = "none|";
/// The panel's height when SolidCraft first docks it, in points (the machinability panel's
/// value, CamCraftLabs#309; SolidCraft 0.60.2 takes at most 1200).
pub const PANEL_HEIGHT: f64 = 720.0;
/// The status after a check (one panel row).
pub const CHECKED: &str = "Checked. Click a finding to see its faces.";

/// One finding's row id and the names of its faces.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// `<n>|<b>.<i>,...`: the finding's number and the (body, `model.faces` index) of each face
    /// SolidCraft has, at most [`MAX_ROW_FACES`].
    pub id: String,
    pub faces: Vec<String>,
}

/// The row of each finding of `c`: `matched[k]` is the SolidCraft face of the check's face `k`.
pub fn rows(
    c: &mold::Check,
    sc: &[ScFace],
    matched: &[Option<usize>],
    bodies: &[String],
) -> Vec<Row> {
    c.report
        .findings
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let marked: Vec<usize> = c
                .marks
                .get(n)
                .filter(|m| m.rule_id == f.rule_id)
                .map(|m| m.faces.clone())
                .unwrap_or_default();
            let names = marked
                .iter()
                .map(|k| faces::label(sc, bodies, matched.get(*k).copied().flatten(), *k))
                .collect();
            let picks: Vec<String> = marked
                .iter()
                .filter_map(|k| matched.get(*k).copied().flatten())
                .filter_map(|j| sc.get(j))
                .take(MAX_ROW_FACES)
                .map(|s| format!("{}.{}", s.body, s.index))
                .collect();
            Row {
                id: format!("{}|{}", n + 1, picks.join(",")),
                faces: names,
            }
        })
        .collect()
}

/// The (body, face index) pairs of a row id. A finding's second and later panel rows carry
/// `|<k>` after the faces, which names no more faces.
pub fn parse_row(row: &str) -> Result<Vec<(usize, usize)>, String> {
    let bad = || format!("row `{row}` is not a finding of this panel; check the design again");
    let mut parts = row.split('|');
    let n = parts.next().ok_or_else(bad)?;
    n.parse::<usize>().map_err(|_| bad())?;
    let picks = parts.next().ok_or_else(bad)?;
    if let Some(k) = parts.next() {
        k.parse::<usize>().map_err(|_| bad())?;
    }
    if parts.next().is_some() {
        return Err(bad());
    }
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

/// True for a row that names no finding (the "no problems" sentence).
pub fn is_info_row(row: &str) -> bool {
    row == NONE_ROW
}

/// Rule id to count.
pub fn rule_counts(c: &mold::Check) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for f in &c.report.findings {
        *out.entry(f.rule_id.clone()).or_insert(0) += 1;
    }
    out
}

fn severity(f: &findings::Finding) -> String {
    panel::severity_id(&f.severity)
}

/// The reply of `check`: what the panel shows, whole, for a script or an agent.
pub fn reply(c: &mold::Check, rows: &[Row], faces: usize, named: usize) -> Value {
    let list: Vec<Value> = c
        .report
        .findings
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let row = rows.get(n);
            json!({
                "rule_id": f.rule_id,
                "severity": severity(f),
                "what": f.what,
                "where": f.location.detail,
                "fix": f.suggestions.first().map(|s| s.fix.clone()),
                "faces": row.map(|r| r.faces.clone()).unwrap_or_default(),
                "row": row.map(|r| r.id.clone()),
                "at": c.marks.get(n).map(|m| m.at),
            })
        })
        .collect();
    let mut out = Map::new();
    out.insert("process".into(), json!(process_of(c)));
    out.insert("material".into(), json!(c.material));
    out.insert("pull".into(), json!(c.pull_label));
    out.insert("parting".into(), json!(c.parting));
    out.insert("nominal_wall".into(), json!(c.nominal_wall));
    out.insert("rating".into(), json!(c.rating));
    out.insert("finding_count".into(), json!(c.report.findings.len()));
    out.insert("rules".into(), json!(rule_counts(c)));
    out.insert("findings".into(), Value::Array(list));
    out.insert("faces".into(), json!(faces));
    out.insert("faces_named".into(), json!(named));
    out.insert("draft_offered".into(), json!(c.draft_script.is_some()));
    Value::Object(out)
}

fn process_of(c: &mold::Check) -> String {
    c.cast
        .as_ref()
        .map_or_else(|| "injection".to_string(), |f| f.process.clone())
}

/// The summary lines under the status: the process and material, the pull and parting plane,
/// the part, and the count of problems, one severity to a row.
pub fn summary_lines(c: &mold::Check, bodies: &[String], faces: usize) -> Vec<String> {
    let wall = c.nominal_wall.map_or("no wall measured".to_string(), |t| {
        format!("nominal wall {} mm", panel::mm(t))
    });
    let part = match bodies {
        [one] => one.clone(),
        many => format!("{} bodies", many.len()),
    };
    let mut sentences = vec![
        c.rating.text.clone(),
        format!("Process {}, material {}.", process_of(c), c.material),
        format!(
            "Pull {}, parting plane at {} mm.",
            c.pull_label,
            panel::mm(c.parting)
        ),
        format!("{part}: {faces} faces, {wall}."),
    ];
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for f in &c.report.findings {
        *by.entry(severity(f)).or_insert(0) += 1;
    }
    match c.report.findings.len() {
        0 => sentences.push("No problems found.".to_string()),
        n => {
            let noun = if n == 1 { "finding" } else { "findings" };
            sentences.push(format!("{n} {noun}:"));
            sentences.extend(
                ["unsafe", "will_fail", "costly", "note"]
                    .iter()
                    .filter_map(|s| {
                        by.get(*s)
                            .map(|n| format!("{n} {}.", panel::severity_word(s)))
                    }),
            );
        }
    }
    sentences
        .iter()
        .flat_map(|t| panel::wrap(t, WIDTH))
        .collect()
}

/// The status rows of the summary table: `sentences`, each from the start of a row, and no
/// empty row (CamCraftLabs#564). A check clears the panel first, so its status takes only the
/// rows it needs; a status drawn later is [`later_status`].
pub fn status(sentences: &[&str]) -> Vec<(String, Cell)> {
    status_rows(
        sentences
            .iter()
            .flat_map(|t| panel::wrap(t, WIDTH))
            .collect(),
    )
}

/// A status drawn over the panel without clearing it (`show`, the `design.changed` listener):
/// `text` on one row when it fits, else each sentence from the start of a row, then empty rows
/// up to [`LATER_STATUS_ROWS`], so it replaces every row of the status before it.
pub fn later_status(text: &str) -> Vec<(String, Cell)> {
    let mut lines = panel::wrap(text, WIDTH);
    if lines.len() > 1 {
        lines = text
            .split_inclusive(". ")
            .flat_map(|s| panel::wrap(s.trim(), WIDTH))
            .collect();
    }
    lines.truncate(LATER_STATUS_ROWS);
    lines.resize(LATER_STATUS_ROWS, String::new());
    status_rows(lines)
}

fn status_rows(lines: Vec<String>) -> Vec<(String, Cell)> {
    lines
        .iter()
        .enumerate()
        .flat_map(|(i, t)| {
            let k = panel::STATUS_ROW + i;
            cell_row("summary", k, &format!("summary{k}"), t)
        })
        .collect()
}

fn cell_row(bind: &str, k: usize, id: &str, text: &str) -> [(String, Cell); 2] {
    [
        (format!("/{bind}/{k}/id"), Cell::Text(id.into())),
        (format!("/{bind}/{k}/text"), Cell::Text(text.into())),
    ]
}

/// `text` as a sentence, in the rows it needs (at most [`SENTENCE_ROWS`]).
fn sentence(text: &str) -> Vec<String> {
    let end = if text.ends_with(['.', '!', '?']) {
        ""
    } else {
        "."
    };
    panel::rows_of(&format!("{text}{end}"), SENTENCE_ROWS)
}

/// The text rows of each finding with their row ids: the severity and what, where, and the
/// first fix, each a sentence that starts its own row.
pub fn finding_rows(c: &mold::Check, rows: &[Row]) -> Vec<(String, String)> {
    if c.report.findings.is_empty() {
        let text = "No problems found for this process, material and pull.";
        return panel::wrap(text, WIDTH)
            .into_iter()
            .map(|t| (NONE_ROW.to_string(), t))
            .collect();
    }
    let mut out = Vec::new();
    for (n, f) in c.report.findings.iter().enumerate() {
        let id = rows
            .get(n)
            .map_or_else(|| format!("{}|", n + 1), |r| r.id.clone());
        let head = format!(
            "{}. {}: {}",
            n + 1,
            panel::severity_word(&severity(f)),
            f.what
        );
        let mut lines = sentence(&head);
        let place = rows
            .get(n)
            .filter(|r| !r.faces.is_empty())
            .map(|r| r.faces.join(", "))
            .or_else(|| f.location.detail.clone());
        if let Some(p) = place {
            lines.extend(sentence(&format!("Where: {p}")));
        }
        if let Some(s) = f.suggestions.first() {
            // A draft fix ends with the step's JSON, which is for a script or an agent: the
            // reply has it.
            let fix = s.fix.split("; SolidCraft step:").next().unwrap_or(&s.fix);
            lines.extend(sentence(&format!("Fix: {fix}")));
        }
        for (k, t) in lines.into_iter().enumerate() {
            let row = if k == 0 {
                id.clone()
            } else {
                format!("{id}|{k}")
            };
            out.push((row, t));
        }
    }
    out
}

/// The panel's cells of a check: the status, the summary and the findings.
pub fn cells(
    c: &mold::Check,
    rows: &[Row],
    bodies: &[String],
    faces: usize,
) -> Vec<(String, Cell)> {
    let mut out = status(&[CHECKED]);
    out.extend(panel::rating_rows(&summary_lines(c, bodies, faces)));
    for (k, (id, text)) in finding_rows(c, rows).iter().enumerate() {
        out.extend(cell_row("findings", k, id, text));
    }
    out
}

/// The panel after a check that did not finish: no rows of an old check; the status says so,
/// and the list says what went wrong and what to do.
pub fn failed_cells(problem: &str, todo: &str) -> Vec<(String, Cell)> {
    let mut out = status(&["Not checked: the check did not finish."]);
    let lines: Vec<String> = [problem, todo]
        .iter()
        .flat_map(|t| panel::wrap(t, WIDTH))
        .collect();
    for (k, t) in lines.iter().enumerate() {
        out.extend(cell_row("findings", k, NONE_ROW, t));
    }
    out
}

/// The buttons at the top of the panel.
pub const TOP_BUTTONS: [(&str, &str); 6] = [
    ("check", "Check again"),
    ("fix-draft", "Fix draft"),
    ("fix-corners", "Round corners"),
    ("make-mold", "Make mold"),
    ("export-report", "Export report"),
    ("settings", "Settings"),
];

/// The panel's widgets, the root first. Plain constants, as the machinability panel's:
/// SolidCraft calls `describe` before the `design.changed` listener too, and building it
/// through JSON costs too much of the listener's fixed fuel (CamCraftLabs#384).
pub const LAYOUT: [Widget; 4] = [
    Widget::Group(&[1, 2, 3]),
    Widget::Toolbar(&TOP_BUTTONS),
    Widget::Table {
        bind: "/summary",
        label: "Summary",
        on_select: None,
    },
    Widget::Table {
        bind: "/findings",
        label: "Findings, most serious first: click one",
        on_select: Some("show"),
    },
];

/// The panel, as `runtime.ui` in plugin.json and `ui-provider.describe` give it.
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
    let mut p = Map::new();
    p.insert("id".into(), json!(crate::options::PANEL));
    p.insert("title".into(), json!(PANEL_TITLE));
    p.insert("zones".into(), json!(["right", "bottom"]));
    p.insert("default_height".into(), json!(PANEL_HEIGHT));
    p.insert("layout".into(), json!({"root": 0, "nodes": nodes}));
    json!({"ui_version": 1, "panels": [Value::Object(p)], "workspaces": []})
}
