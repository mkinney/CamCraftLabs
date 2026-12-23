//! The reply of `check` and the docked panel: the check's settings and nominal wall, then each
//! finding in short rows (severity and what, where, the first fix), most serious first as the
//! check sorts them. A click on any row of a finding selects its faces. The panel's layout (rows
//! that fit the panel's width, the summary, status and findings rows, the buttons and tables, the
//! declarations) is the `plugin-panel` crate's, shared with the machinability plugin
//! (CamCraftLabs#575), so a layout fix is made once for both panels.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::text::{severity as severity_word, t, tf, tn};
use machinability_plugin::faces::{self, ScFace};
use plugin_panel::{self as panel, Cell, WIDTH};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub use crate::layout::{LAYOUT, TOP_BUTTONS, panel_declarations};

/// The most faces one finding's row selects (and names in its id).
pub const MAX_ROW_FACES: usize = 32;
/// The most panel rows of a finding's "what", "where" and first fix sentences. A sentence of
/// usual length is shown whole (CamCraftLabs#564); the limit only stops a list of hundreds of
/// faces from filling the panel. The reply has the whole text.
pub const SENTENCE_ROWS: usize = 8;
/// The text id of the panel's title. SolidCraft's header puts the plugin's name before it, so it
/// is not the name again (CamCraftLabs#564).
pub const PANEL_TITLE: &str = "panel.title";
/// The rows of a status drawn over the panel without clearing it (a click, the listener): each
/// such status fills them all, so none leaves a row of a longer one before it.
pub const LATER_STATUS_ROWS: usize = panel::STATUS_ROWS;
/// The row id of the "no problems" sentence, which names no faces.
pub const NONE_ROW: &str = "none|";
/// The panel's height when SolidCraft first docks it, in points (the machinability panel's
/// value, CamCraftLabs#309; SolidCraft 0.60.2 takes at most 1200).
pub const PANEL_HEIGHT: f64 = 720.0;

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
    rows_of(&c.report.findings, &c.marks, 0, (sc, matched, bodies))
}

/// The rows of `list` (findings or hints) with their `marks`, numbered from `first + 1`.
pub fn rows_of(
    list: &[findings::Finding],
    marks: &[mold::check::Mark],
    first: usize,
    (sc, matched, bodies): (&[ScFace], &[Option<usize>], &[String]),
) -> Vec<Row> {
    list.iter()
        .enumerate()
        .map(|(n, f)| {
            let marked: Vec<usize> = marks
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
                id: format!("{}|{}", first + n + 1, picks.join(",")),
                faces: names,
            }
        })
        .collect()
}

/// The (body, face index) pairs of a row id. A finding's second and later panel rows carry
/// `|<k>` after the faces, which names no more faces.
pub fn parse_row(row: &str) -> Result<Vec<(usize, usize)>, String> {
    let bad = || tf("error.row", &[("row", &row)]);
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
                "measured": f.why.measured,
                "limit": f.why.limit,
                "fix": f.suggestions.first().map(|s| s.fix.clone()),
                "faces": row.map(|r| r.faces.clone()).unwrap_or_default(),
                "row": row.map(|r| r.id.clone()),
                "at": c.marks.get(n).map(|m| m.at),
            })
        })
        .collect();
    let mut out = Map::new();
    out.insert("schema".into(), json!(crate::reply::SCHEMA));
    out.insert("process".into(), json!(process_of(c)));
    out.insert("material".into(), json!(c.material));
    out.insert("pull".into(), json!(c.pull_label));
    out.insert("parting".into(), json!(c.parting));
    out.insert("parting_raised".into(), json!(c.parting_raised));
    out.insert("nominal_wall".into(), json!(c.nominal_wall));
    out.insert("rating".into(), json!(c.rating));
    out.insert("finding_count".into(), json!(c.report.findings.len()));
    out.insert("rules".into(), json!(rule_counts(c)));
    out.insert("findings".into(), Value::Array(list));
    out.insert("faces".into(), json!(faces));
    out.insert("faces_named".into(), json!(named));
    let readings: Vec<_> = c.hinges.iter().map(|h| &h.readings).collect();
    out.insert("hinges".into(), json!(readings));
    out.insert("draft_offered".into(), json!(c.draft_script.is_some()));
    Value::Object(out)
}

fn process_of(c: &mold::Check) -> String {
    c.process.clone()
}

/// The summary lines under the status: the process and material, the pull and parting plane,
/// the part, and the count of problems, one severity to a row.
pub fn summary_lines(c: &mold::Check, bodies: &[String], faces: usize) -> Vec<String> {
    let wall = match c.nominal_wall {
        Some(mm) => tf("summary.wall", &[("wall", &panel::mm(mm))]),
        None => t("summary.no_wall").to_string(),
    };
    let part = match bodies {
        [one] => one.clone(),
        many => tf("summary.bodies", &[("n", &many.len())]),
    };
    let mut sentences = vec![
        c.rating.text.clone(),
        tf(
            "summary.process",
            &[("process", &process_of(c)), ("material", &c.material)],
        ),
        tf(
            "summary.pull",
            &[("pull", &c.pull_label), ("height", &panel::mm(c.parting))],
        ),
    ];
    // Why the default plane is not at the part's lowest point (CamCraftLabs#971).
    sentences.extend(c.parting_raised.as_ref().map(mold::parting::raised_note));
    sentences.push(tf(
        "summary.part",
        &[("part", &part), ("faces", &faces), ("wall", &wall)],
    ));
    sentences.extend(crate::hinge::sentences(c));
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for f in &c.report.findings {
        *by.entry(severity(f)).or_insert(0) += 1;
    }
    match c.report.findings.len() {
        0 => sentences.push(t("summary.none").to_string()),
        n => {
            let forms = ("summary.findings.one", "summary.findings.other");
            sentences.push(tn(forms, n, &[]));
            sentences.extend(
                ["unsafe", "will_fail", "costly", "note"]
                    .iter()
                    .filter_map(|s| {
                        let n = by.get(*s)?;
                        Some(tf(
                            "summary.count",
                            &[("n", n), ("severity", &severity_word(s))],
                        ))
                    }),
            );
        }
    }
    match c.hints.len() {
        0 => {}
        n => sentences.push(tn(("summary.hints.one", "summary.hints.other"), n, &[])),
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
    panel::status_sentences(sentences)
}

/// A status drawn over the panel without clearing it (`show`, the `design.changed` listener):
/// `text` on one row when it fits, else each sentence from the start of a row, then empty rows
/// up to [`LATER_STATUS_ROWS`], so it replaces every row of the status before it.
pub fn later_status(text: &str) -> Vec<(String, Cell)> {
    panel::later_status(text, LATER_STATUS_ROWS)
}

/// A status drawn over the panel without clearing it, when `shown` has the status texts that the
/// panel can show now ([`shown_over`]): it is padded to the rows they need, not to
/// [`LATER_STATUS_ROWS`], so a click after a check adds no empty row (CamCraftLabs#564). With
/// `shown` empty it is [`later_status`].
pub fn later_status_over(text: &str, shown: &[&str]) -> Vec<(String, Cell)> {
    panel::later_status_over(text, shown, LATER_STATUS_ROWS)
}

/// The status texts that the panel can show now, for [`later_status_over`]: `noted` (the text
/// that an edit entry noted last) and each text that the `design.changed` listener draws without
/// a note (`status.stale`, `status.other_design` and `last_status`, the check record's). The
/// listener is read-only and cannot note, so its texts are always counted. With no note the
/// panel's status is not known: the result is empty and a status fills every status row.
pub fn shown_over<'a>(noted: Option<&'a str>, last_status: Option<&'a str>) -> Vec<&'a str> {
    let Some(noted) = noted else {
        return Vec::new();
    };
    let mut shown = vec![noted, t("status.stale"), t("status.other_design")];
    shown.extend(last_status.filter(|t| !t.is_empty()));
    shown
}

/// The status after a fix, drawn over the check just drawn on a cleared panel: the rows it
/// needs, no empty row, and the whole text up to [`LATER_STATUS_ROWS`] rows (CamCraftLabs#564).
pub fn status_after_fix(text: &str) -> Vec<(String, Cell)> {
    panel::status_after_draw(text, LATER_STATUS_ROWS)
}

/// `text` as a sentence, in the rows it needs (at most [`SENTENCE_ROWS`]).
pub fn sentence(text: &str) -> Vec<String> {
    panel::sentence(text, SENTENCE_ROWS)
}

/// The text rows of each finding with their row ids: the severity and what, where, and the
/// first fix, each a sentence that starts its own row.
pub fn finding_rows(c: &mold::Check, rows: &[Row]) -> Vec<(String, String)> {
    if c.report.findings.is_empty() {
        return panel::wrap(t("finding.none"), WIDTH)
            .into_iter()
            .map(|t| (NONE_ROW.to_string(), t))
            .collect();
    }
    let mut out = Vec::new();
    for (n, f) in c.report.findings.iter().enumerate() {
        let id = rows
            .get(n)
            .map_or_else(|| format!("{}|", n + 1), |r| r.id.clone());
        let word = severity_word(&severity(f));
        let head = tf(
            "finding.head",
            &[("n", &(n + 1)), ("severity", &word), ("what", &f.what)],
        );
        let mut lines = sentence(&head);
        let place = rows
            .get(n)
            .filter(|r| !r.faces.is_empty())
            .map(|r| r.faces.join(", "))
            .or_else(|| f.location.detail.clone());
        if let Some(p) = place {
            lines.extend(sentence(&tf("finding.where", &[("place", &p)])));
        }
        if let Some(s) = f.suggestions.first() {
            // A draft fix ends with the step's JSON, which is for a script or an agent: the
            // reply has it.
            let fix = mold::catalog::without_step(&s.fix);
            lines.extend(sentence(&tf("finding.fix", &[("fix", &fix)])));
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
    let mut out = status(&[t("status.checked")]);
    out.extend(panel::rating_rows(&summary_lines(c, bodies, faces)));
    out.extend(panel::list_rows("findings", &finding_rows(c, rows)));
    out
}

/// The panel after a check that did not finish: no rows of an old check; the status says so,
/// and the list says what went wrong and what to do.
pub fn failed_cells(problem: &str, todo: &str) -> Vec<(String, Cell)> {
    let mut out = status(&[t("status.not_checked")]);
    let lines: Vec<(String, String)> = [problem, todo]
        .iter()
        .flat_map(|t| panel::wrap(t, WIDTH))
        .map(|t| (NONE_ROW.to_string(), t))
        .collect();
    out.extend(panel::list_rows("findings", &lines));
    out
}
