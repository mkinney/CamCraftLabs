//! The hints table of the panel and the `hints` of the `check` reply (CamCraftLabs#571): the
//! gate, weld-line and vent hints of the mold check, advice only, each with its rule and source.
//! A click on a hint selects its faces, as a click on a finding does: its rows are numbered on
//! from the findings, so one row id names one finding or one hint.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::report::{Row, rows_of, sentence};
use crate::text::{severity, t, tf};
use machinability_plugin::faces::ScFace;
use plugin_panel::{self as panel, Cell, WIDTH, cell_row};
use serde_json::{Value, json};

/// The table the hints fill.
pub const BIND: &str = "hints";
/// The row id of the "no hints" sentence, which names no faces (as the findings' "none|").
pub const NONE_ROW: &str = crate::report::NONE_ROW;

/// The row of each hint of `c`, numbered after the findings.
pub fn rows(
    c: &mold::Check,
    sc: &[ScFace],
    matched: &[Option<usize>],
    bodies: &[String],
) -> Vec<Row> {
    rows_of(
        &c.hints,
        &c.hint_marks,
        c.report.findings.len(),
        (sc, matched, bodies),
    )
}

/// The hints as the `check` reply gives them: rule, severity, what, where, the first advice and
/// the source of the rule.
pub fn reply(c: &mold::Check, rows: &[Row]) -> Value {
    let list: Vec<Value> = c
        .hints
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let row = rows.get(n);
            json!({
                "rule_id": f.rule_id,
                "severity": panel::severity_id(&f.severity),
                "what": f.what,
                "where": f.location.detail,
                "fix": f.suggestions.first().map(|s| s.fix.clone()),
                "source": f.why.source.show(),
                "faces": row.map(|r| r.faces.clone()).unwrap_or_default(),
                "row": row.map(|r| r.id.clone()),
                "at": c.hint_marks.get(n).map(|m| m.at),
            })
        })
        .collect();
    Value::Array(list)
}

/// The text rows of each hint with their row ids: the severity and what, where, the first
/// advice, and the rule with its source, each a sentence that starts its own row.
pub fn hint_rows(c: &mold::Check, rows: &[Row]) -> Vec<(String, String)> {
    if c.hints.is_empty() {
        return panel::wrap(t("hint.none"), WIDTH)
            .into_iter()
            .map(|t| (NONE_ROW.to_string(), t))
            .collect();
    }
    let first = c.report.findings.len();
    let mut out = Vec::new();
    for (n, f) in c.hints.iter().enumerate() {
        let id = rows
            .get(n)
            .map_or_else(|| format!("{}|", first + n + 1), |r| r.id.clone());
        let word = severity(&panel::severity_id(&f.severity));
        let number = first + n + 1;
        let mut lines = sentence(&tf(
            "finding.head",
            &[("n", &number), ("severity", &word), ("what", &f.what)],
        ));
        let place = rows
            .get(n)
            .filter(|r| !r.faces.is_empty())
            .map(|r| r.faces.join(", "))
            .or_else(|| f.location.detail.clone());
        if let Some(p) = place {
            lines.extend(sentence(&tf("finding.where", &[("place", &p)])));
        }
        if let Some(s) = f.suggestions.first() {
            lines.extend(sentence(&tf("hint.advice", &[("fix", &s.fix)])));
        }
        lines.extend(sentence(&tf(
            "hint.rule",
            &[("rule", &f.rule_id), ("source", &f.why.source.show())],
        )));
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

/// The cells of the hints table.
pub fn cells(c: &mold::Check, rows: &[Row]) -> Vec<(String, Cell)> {
    hint_rows(c, rows)
        .iter()
        .enumerate()
        .flat_map(|(k, (id, text))| cell_row(BIND, k, id, text))
        .collect()
}
