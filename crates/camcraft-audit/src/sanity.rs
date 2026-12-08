//! `audit_project` checks that read the project beyond its parameters: the
//! cached moves of an operation (does it ever cut?), its resolved clearance
//! height against the stock, and the operation names. Provenance: our own
//! checks; the cached-move layout (`operation.cache.moves` with `kind`
//! `rapid`, `feed` or `plunge`, coordinates in the part frame) is read from
//! CamCraft's catalog projects, where a drill's entry moves carry `plunge`.

use std::collections::BTreeMap;

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build};
use crate::heights::Frames;
use crate::posted::MILL3;

/// Slack for the project's own values (its coordinates carry many decimals).
const EPS: f64 = 1e-6;

/// The findings of the sanity rules.
pub fn check(label: &str, entities: &[Value], frames: &Frames) -> Vec<Finding> {
    let mut out = Vec::new();
    if let Some((_, stock_hi)) = frames.stock {
        for e in entities
            .iter()
            .filter(|e| e["kind"].as_str() == Some("operation"))
        {
            if let Some(f) = air_cut(label, e, stock_hi[2]) {
                out.push(f);
            }
            if let Some(f) = clearance_low(label, e, frames, stock_hi[2]) {
                out.push(f);
            }
        }
    }
    out.extend(names(label, entities));
    out
}

/// The kind of an operation's single parameter block.
fn param_kind(e: &Value) -> Option<(&str, &Value)> {
    e["operation"]["params"]
        .as_object()?
        .iter()
        .next()
        .map(|(k, v)| (k.as_str(), v))
}

/// An operation whose cached moves never bring the tool to or below the top
/// of the stock at a cutting rate: it cuts air (PRJ-OPS-04). Only the
/// 3-axis milling kinds are judged (the same guard as the posted checks);
/// a probe or a lathe move means something else there.
fn air_cut(label: &str, e: &Value, stock_top: f64) -> Option<Finding> {
    let (kind, _) = param_kind(e)?;
    if !MILL3.contains(&kind) {
        return None;
    }
    let moves = e["operation"]["cache"]["moves"].as_array()?;
    if moves.is_empty() {
        return None;
    }
    // The Z of a move's end, in the part frame (the cache is in part
    // coordinates; the work offset is not applied here).
    let cuts = moves.iter().any(|m| {
        m["kind"].as_str().is_some_and(|k| k != "rapid")
            && m["to"][2].as_f64().is_some_and(|z| z <= stock_top + EPS)
    });
    if cuts {
        return None;
    }
    let name = e["name"].as_str().unwrap_or("(unnamed operation)");
    Some(build(label, Spec {
        rule: "PRJ-OPS-04",
        severity: Severity::Costly,
        what: format!("operation `{name}` cuts air: none of its cached moves reaches the stock at a cutting rate"),
        detail: format!("operation {name}"),
        why: "Every move of the operation stays above the top of the stock, or runs as a rapid: the operation spends machine time and tool life without removing material.".into(),
        values: Some((
            format!("{} moves, none at or below the stock top", moves.len()),
            "one move at or below the stock top at a feed or plunge rate".into(),
        )),
        fixes: vec![
            ("Check the operation's heights and its source: it may target a region the stock does not cover.", "Moving the stock or the operation changes the part."),
            ("Remove the operation if another one already cuts this area.", "The area is then left to the operations that remain."),
        ],
    }))
}

/// An operation whose resolved clearance height is below the top of the
/// stock: its rapid travel runs through unmachined material (PRJ-OPS-05).
fn clearance_low(label: &str, e: &Value, frames: &Frames, stock_top: f64) -> Option<Finding> {
    let (kind, prm) = param_kind(e)?;
    if !MILL3.contains(&kind) {
        return None;
    }
    let cz = frames.height(&prm["clearance_z"])?;
    if cz >= stock_top - EPS {
        return None;
    }
    let name = e["name"].as_str().unwrap_or("(unnamed operation)");
    Some(build(label, Spec {
        rule: "PRJ-OPS-05",
        severity: Severity::Costly,
        what: format!("operation `{name}` has its clearance height below the top of the stock"),
        detail: format!("operation {name}"),
        why: "The clearance height is where the tool travels between cuts; below the top of the stock that travel runs through material the operation has not removed yet, which can strike the tool or the work.".into(),
        values: Some((
            format!("clearance {cz:.3}"),
            format!("at or above the stock top {stock_top:.3}"),
        )),
        fixes: vec![
            ("Raise the clearance height to the top of the stock or above it.", "A higher clearance adds travel time."),
            ("Check that the stock and the operation belong to the same setup.", "A stock of another setup is not the one this operation cuts."),
        ],
    }))
}

/// Duplicate and empty operation names (PRJ-DOC-01): the name is how a
/// person and the posted program refer to an operation.
fn names(label: &str, entities: &[Value]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut by_name: BTreeMap<&str, usize> = BTreeMap::new();
    for e in entities
        .iter()
        .filter(|e| e["kind"].as_str() == Some("operation"))
    {
        match e["name"].as_str() {
            None => out.push(build(label, empty_name())),
            Some("") => out.push(build(label, empty_name())),
            Some(n) => {
                *by_name.entry(n).or_default() += 1;
            }
        }
    }
    for (n, count) in by_name {
        if count > 1 {
            out.push(build(label, Spec {
                rule: "PRJ-DOC-01",
                severity: Severity::Costly,
                what: format!("operations {} share the name `{n}`", count),
                detail: format!("operations {n}"),
                why: "The name is how a person, the posted program and a fix refer to an operation; with the same name on several operations, a finding or a change cannot be traced to one of them.".into(),
                values: Some((format!("{count} operations named `{n}`"), "one operation per name".into())),
                fixes: vec![("Give each operation its own name.", "None for the result; the posted section names change.")],
            }));
        }
    }
    out
}

fn empty_name() -> Spec<'static> {
    Spec {
        rule: "PRJ-DOC-01",
        severity: Severity::Costly,
        what: "an operation has no name".into(),
        detail: "project".into(),
        why: "The name is how a person, the posted program and a fix refer to an operation; an unnamed operation cannot be found or cited.".into(),
        values: None,
        fixes: vec![("Name the operation after what it cuts.", "None for the result.")],
    }
}
