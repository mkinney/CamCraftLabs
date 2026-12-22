//! Tidy history's checks and record (CamCraftLabs#989): the warnings in plain words, the plan kept
//! between the preview and Apply with a signature of the timeline it was made for, the calls an
//! Apply makes, and the check after it that every body is as it was (same names, volume and box).
//! Provenance: our own code against SolidCraft's command schemas (`document.inspect`,
//! `timeline.rename`, `timeline.group`; Apache-2.0), v0.67.0 to v0.68.0.

use crate::text::tf;
use crate::tidy::{Folder, MAX_TIDY, Plan, Rename};
use serde_json::{Value, json};
use std::borrow::Cow;

/// The user-storage key of the kept plan.
pub const KEY: &str = "tidy";
/// The largest kept plan, bytes of compact JSON: with the panel's own record it stays inside
/// SolidCraft's 64 KiB of user storage for a plugin ([`crate::state::MAX_BYTES`]).
pub const MAX_RECORD: usize = 24 * 1024;
/// How far a body's volume may move, relative, and its box, mm, before the check fails. A rename
/// or a folder changes no shape, so anything above rounding is a fault.
const VOLUME_TOL: f64 = 1e-9;
const BOX_TOL: f64 = 1e-6;

/// A step's warning, with what to do about it when the plugin knows the warning.
#[derive(Debug, Clone, PartialEq)]
pub struct Advice {
    pub step: String,
    pub warning: String,
    /// What to do, in the plugin's language; `None` for a warning the plugin does not know.
    pub advice: Option<String>,
}

/// The text between the first pair of backticks after `after` in `s`.
fn quoted<'a>(s: &'a str, after: &str) -> Option<&'a str> {
    let rest = s.get(s.find(after)? + after.len()..)?;
    let start = rest.find('`')? + 1;
    let len = rest.get(start..)?.find('`')?;
    rest.get(start..start + len)
}

/// [`Advice`] for `warning` of step `step`. SolidCraft's warning for a join whose new piece
/// does not touch the body ("the joined piece doesn't touch `X`, so `X` is now in 2 separate
/// pieces") gets: make the pieces separate bodies. The plugin only offers it.
pub fn advice(step: &str, warning: &str) -> Advice {
    let apart = warning
        .contains("doesn't touch")
        .then(|| quoted(warning, "touch"));
    let advice = apart.map(|body| {
        let body = body.unwrap_or("?");
        tf("tidy.advice.apart", &[("step", step), ("body", body)])
    });
    Advice {
        step: step.to_string(),
        warning: warning.to_string(),
        advice,
    }
}

/// The rows of the panel's Tidy history table: (step, change), for each rename, folder and
/// warning of `plan`.
pub fn rows(plan: &Plan) -> Vec<(String, String)> {
    let renames = plan
        .renames
        .iter()
        .map(|r| (r.from.clone(), tf("tidy.row.rename", &[("to", &r.to)])));
    let folders = plan.folders.iter().map(|f| {
        let n = f.features.len().to_string();
        (f.name.clone(), tf("tidy.row.folder", &[("n", &n)]))
    });
    let warnings = plan.warnings.iter().map(|w| {
        let text = match &w.advice {
            Some(a) => format!("{} {a}", w.warning),
            None => w.warning.clone(),
        };
        (
            w.step.clone(),
            tf("tidy.row.warning", &[("warning", &text)]),
        )
    });
    renames.chain(folders).chain(warnings).collect()
}

/// The status line of a preview of `plan`.
pub fn preview_status(plan: &Plan) -> String {
    let key = if plan.renames.is_empty() && plan.folders.is_empty() {
        "tidy.status.nothing"
    } else {
        "tidy.status.preview"
    };
    counts(key, plan)
}

/// The status line after an Apply of `plan`.
pub fn applied_status(plan: &Plan) -> String {
    counts("tidy.status.applied", plan)
}

fn counts(key: &str, plan: &Plan) -> String {
    let (r, f, w) = (
        plan.renames.len().to_string(),
        plan.folders.len().to_string(),
        plan.warnings.len().to_string(),
    );
    tf(key, &[("renames", &r), ("folders", &f), ("warnings", &w)])
}

/// A 64-bit FNV-1a hash of `parts`, as hex.
fn hash<'a>(parts: impl Iterator<Item = Cow<'a, str>>) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for b in part.bytes().chain([0u8]) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

/// The signature of a design's timeline in a `document.inspect` reply: each step's id, name, type
/// and whether it is after the timeline marker, and each folder's id, name and steps. A plan is
/// applied only to the timeline it was made for, so moving the marker after the preview refuses it.
pub fn signature(doc: &Value) -> String {
    let rows = doc.get("timeline").and_then(Value::as_array);
    let steps = rows.into_iter().flatten().flat_map(|r| {
        let back = r.get("rolled_back").and_then(Value::as_bool) == Some(true);
        let [id, name, kind] =
            ["id", "name", "type"].map(|k| r.get(k).map(Value::to_string).unwrap_or_default());
        [id, name, kind, if back { "1" } else { "0" }.to_string()].map(Cow::Owned)
    });
    let folders = doc.get("timeline_folders").and_then(Value::as_array);
    let folders = folders.into_iter().flatten().flat_map(|f| {
        ["id", "name", "features"]
            .map(|k| Cow::Owned(f.get(k).map(Value::to_string).unwrap_or_default()))
    });
    hash(steps.chain([Cow::Borrowed("\u{1}")]).chain(folders))
}

/// The plan as the preview's reply gives it and the record keeps it.
pub fn plan_json(plan: &Plan) -> Value {
    json!({
        "renames": plan.renames.iter()
            .map(|r| json!({"feature": r.feature, "from": r.from, "to": r.to}))
            .collect::<Vec<_>>(),
        "folders": plan.folders.iter()
            .map(|f| json!({"name": f.name, "features": f.features}))
            .collect::<Vec<_>>(),
        "warnings": plan.warnings.iter()
            .map(|w| json!({"step": w.step, "warning": w.warning, "advice": w.advice}))
            .collect::<Vec<_>>(),
    })
}

/// The record of `plan`, made for the timeline `sig` of the design `document`; `None` when it is
/// over [`MAX_RECORD`] or has more writes than one Apply may make ([`MAX_TIDY`]).
pub fn record(plan: &Plan, sig: &str, document: Option<&str>) -> Option<Value> {
    if plan.renames.len() + plan.folders.len() > MAX_TIDY {
        return None;
    }
    let renames: Vec<Value> = plan
        .renames
        .iter()
        .map(|r| json!([r.feature, r.to]))
        .collect();
    let folders: Vec<Value> = plan
        .folders
        .iter()
        .map(|f| json!([f.name, f.features]))
        .collect();
    let v = json!({"document": document, "sig": sig, "renames": renames, "folders": folders});
    (v.to_string().len() <= MAX_RECORD).then_some(v)
}

/// The plan of a kept record, when it was made for the design `document` and the timeline `sig`.
pub fn load(v: &Value, sig: &str, document: Option<&str>) -> Option<Plan> {
    if v.get("document").and_then(Value::as_str) != document || v.get("sig")?.as_str()? != sig {
        return None;
    }
    let renames = v.get("renames")?.as_array()?.iter().map(|r| {
        Some(Rename {
            feature: r.get(0)?.as_u64()?,
            from: String::new(),
            to: r.get(1)?.as_str()?.to_string(),
        })
    });
    let folders = v.get("folders")?.as_array()?.iter().map(|f| {
        Some(Folder {
            name: f.get(0)?.as_str()?.to_string(),
            features: f
                .get(1)?
                .as_array()?
                .iter()
                .map(Value::as_u64)
                .collect::<Option<_>>()?,
        })
    });
    Some(Plan {
        renames: renames.collect::<Option<_>>()?,
        folders: folders.collect::<Option<_>>()?,
        warnings: Vec::new(),
    })
}

/// The calls of an Apply, in order: every rename, then every folder.
pub fn calls(plan: &Plan) -> Vec<(&'static str, Value)> {
    let renames = plan.renames.iter().map(|r| {
        (
            "timeline.rename",
            json!({"feature": r.feature, "name": r.to}),
        )
    });
    let folders = plan.folders.iter().map(|f| {
        (
            "timeline.group",
            json!({"name": f.name, "features": f.features}),
        )
    });
    renames.chain(folders).collect()
}

/// Each body of a `document.inspect` reply with `measure: true`: (name, volume, box min and max).
fn measured(doc: &Value) -> Vec<(String, Option<f64>, Vec<f64>)> {
    let rows = doc.get("bodies").and_then(Value::as_array);
    let mut out: Vec<_> = rows
        .into_iter()
        .flatten()
        .map(|b| {
            let name = b.get("name").and_then(Value::as_str).unwrap_or_default();
            let volume = b.get("volume_mm3").and_then(Value::as_f64);
            let corner = |k: &str| {
                let c = b
                    .get("bbox")
                    .and_then(|x| x.get(k))
                    .and_then(Value::as_array);
                c.into_iter()
                    .flatten()
                    .filter_map(Value::as_f64)
                    .collect::<Vec<_>>()
            };
            (
                name.to_string(),
                volume,
                [corner("min"), corner("max")].concat(),
            )
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Whether the bodies of two `document.inspect` replies with `measure: true` are the same: the
/// same names, and for each the same volume and box. `Err` names the first difference.
pub fn same_bodies(before: &Value, after: &Value) -> Result<(), String> {
    let (a, b) = (measured(before), measured(after));
    if a.len() != b.len() {
        return Err(format!("{} bodies before, {} after", a.len(), b.len()));
    }
    for ((name, va, ba), (other, vb, bb)) in a.iter().zip(&b) {
        if name != other {
            return Err(format!("body `{name}` is now `{other}`"));
        }
        let volume_moved = match (va, vb) {
            (Some(x), Some(y)) => (x - y).abs() > VOLUME_TOL * x.abs().max(1.0),
            (None, None) => false,
            _ => true,
        };
        let box_moved =
            ba.len() != bb.len() || ba.iter().zip(bb).any(|(x, y)| (x - y).abs() > BOX_TOL);
        if volume_moved || box_moved {
            return Err(format!("body `{name}` changed shape"));
        }
    }
    Ok(())
}
