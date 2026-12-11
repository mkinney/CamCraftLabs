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
/// The most face names one finding's row shows.
const MAX_NAMES: usize = 6;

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

/// Reads a row id written by [`rows`]: the (body, face index) pairs to select.
pub fn parse_row(row: &str) -> Result<Vec<(usize, usize)>, String> {
    let bad = || format!("row `{row}` is not a finding of this panel; rate the design again");
    let (n, picks) = row.split_once('|').ok_or_else(bad)?;
    n.parse::<usize>().map_err(|_| bad())?;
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

fn shorten(names: &[String]) -> String {
    let mut s = names
        .iter()
        .take(MAX_NAMES)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > MAX_NAMES {
        s.push_str(&format!(" and {} more", names.len() - MAX_NAMES));
    }
    s
}

/// The panel's cells: `/summary` (item and value rows), `/deductions` and `/findings`.
pub fn cells(
    a: &Analysis,
    b: &Brep,
    bodies: &[String],
    names: &[Vec<String>],
    ids: &[String],
) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    let mut summary = |item: &str, value: String| {
        let row = out.len() / 3;
        out.push((
            format!("/summary/{row}/id"),
            Cell::Text(item.to_lowercase()),
        ));
        out.push((format!("/summary/{row}/item"), Cell::Text(item.into())));
        out.push((format!("/summary/{row}/value"), Cell::Text(value)));
    };
    summary("Score", format!("{:.0} of 100 ({})", a.score, a.verdict));
    summary(
        "Setups",
        format!("{} ({})", a.setups, a.setup_directions.join(" ")),
    );
    summary(
        "Material",
        format!("{} (score x {:.2})", a.material, a.material_factor),
    );
    let s = a.bbox_size;
    summary(
        "Part",
        format!(
            "{} ({:.1} x {:.1} x {:.1} mm, {} faces)",
            bodies.join(", "),
            s[0],
            s[1],
            s[2],
            b.faces.len()
        ),
    );
    summary("Status", "Rated the design as it is now.".into());
    for (i, d) in a.deductions.iter().enumerate() {
        out.push((format!("/deductions/{i}/id"), Cell::Text(d.rule_id.clone())));
        out.push((
            format!("/deductions/{i}/rule"),
            Cell::Text(d.rule_id.clone()),
        ));
        out.push((
            format!("/deductions/{i}/count"),
            Cell::Integer(d.count as i64),
        ));
        out.push((format!("/deductions/{i}/points"), Cell::Number(d.points)));
    }
    for (i, f) in a.report.findings.iter().enumerate() {
        let id = ids.get(i).cloned().unwrap_or_default();
        let faces = names.get(i).map(|n| shorten(n)).unwrap_or_default();
        out.push((format!("/findings/{i}/id"), Cell::Text(id)));
        let severity = serde_json::to_value(f.severity)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        out.push((format!("/findings/{i}/severity"), Cell::Text(severity)));
        out.push((format!("/findings/{i}/rule"), Cell::Text(f.rule_id.clone())));
        out.push((format!("/findings/{i}/what"), Cell::Text(f.what.clone())));
        out.push((format!("/findings/{i}/faces"), Cell::Text(faces)));
    }
    out
}

/// The one summary cell that says the rating is out of date or what went wrong.
pub fn status(text: &str) -> Vec<(String, Cell)> {
    vec![("/summary/4/value".into(), Cell::Text(text.into()))]
}

/// The panel's declarations, as `runtime.ui` in plugin.json holds them. The component's
/// `ui-provider.describe` returns the same (the host checks that the two agree).
pub fn panel_declarations() -> Value {
    let col = |key: &str, label: &str| json!({"key": key, "label": label, "unit": null});
    let table = |bind: &str, columns: Vec<Value>, on_select: Value| {
        json!({"widget": {"table": {"bind": bind, "row_id": "id", "columns": columns,
            "select": if on_select.is_null() { "none" } else { "single" },
            "on_select": on_select, "on_edit": null}}})
    };
    let nodes = vec![
        json!({"widget": {"group": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}}),
        json!({"widget": {"toolbar": [
            {"label": "Rate again", "icon": null, "entry": "rate"},
            {"label": "Settings", "icon": null, "entry": "settings"}
        ]}}),
        table(
            "/summary",
            vec![col("item", "Item"), col("value", "Value")],
            Value::Null,
        ),
        json!({"widget": {"text": "Deductions from 100"}}),
        table(
            "/deductions",
            vec![
                col("rule", "Rule"),
                col("count", "Findings"),
                col("points", "Points"),
            ],
            Value::Null,
        ),
        json!({"widget": {"text": "Findings: click one to select its faces in the model"}}),
        table(
            "/findings",
            vec![
                col("severity", "Severity"),
                col("rule", "Rule"),
                col("what", "What"),
                col("faces", "Faces"),
            ],
            json!("show"),
        ),
        json!({"widget": {"text": "Apply fix (MACH-SHARP-CORNER): click a sharp corner above, then round it, all like it, or all. One Undo takes a fix back."}}),
        json!({"widget": {"toolbar": crate::manifest::FIX_BUTTONS
            .iter()
            .map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}))
            .collect::<Vec<_>>()}}),
        // The hole and radius fixes (CamCraftLabs#312): each button fixes only rows of its own
        // rule; a click on a row says in the status line which of them apply and what they do.
        json!({"widget": {"text": "Apply fix (holes, small radii): click a row above (the Status line says which fix applies), then press it."}}),
        json!({"widget": {"toolbar": crate::manifest::HOLE_BUTTONS
            .iter()
            .map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}))
            .collect::<Vec<_>>()}}),
    ];
    let mut panel = Map::new();
    panel.insert("id".into(), json!(crate::options::PANEL));
    panel.insert("title".into(), json!("Machinability"));
    panel.insert("zones".into(), json!(["right", "bottom"]));
    panel.insert("layout".into(), json!({"root": 0, "nodes": nodes}));
    json!({"ui_version": 1, "panels": [Value::Object(panel)], "workspaces": []})
}
