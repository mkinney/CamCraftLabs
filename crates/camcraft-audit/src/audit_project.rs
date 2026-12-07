//! `audit_project`: checks of a `.camproj` project file. First set only (the
//! tools and one check of an operation's stepdown); the other areas of CamCraftLabs#19
//! are not done yet. Every limit here is the project's own data (the tool
//! that the operation names), so the finding cites that data, not a handbook.
//! Provenance: our own checks; the file layout is read from CamCraft's
//! catalog projects (`entities` with `kind` operation, tool, stock).

use std::collections::BTreeMap;

use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use serde_json::Value;

const TOOL: &str = "camcraft-audit";

/// What one finding needs besides its place.
pub(crate) struct Spec<'a> {
    pub rule: &'a str,
    pub severity: Severity,
    pub what: String,
    pub detail: String,
    pub why: String,
    /// `(measured, limit)`.
    pub values: Option<(String, String)>,
    pub fixes: Vec<(&'a str, &'a str)>,
}

pub(crate) fn build(label: &str, s: Spec) -> Finding {
    Finding {
        tool: TOOL.into(),
        rule_id: s.rule.into(),
        severity: s.severity,
        what: s.what,
        location: Location {
            file: Some(label.into()),
            detail: Some(s.detail),
            ..Location::default()
        },
        why: Why {
            text: s.why,
            measured: s.values.as_ref().map(|v| v.0.clone()),
            limit: s.values.map(|v| v.1),
            source: Source {
                document: Some(format!("{label} (the project's own data)")),
                ..Source::default()
            },
        },
        suggestions: s
            .fixes
            .into_iter()
            .map(|(fix, trade_off)| Suggestion {
                fix: fix.into(),
                trade_off: trade_off.into(),
                confidence: Confidence::Unsure,
            })
            .collect(),
        no_safe_suggestion: None,
    }
}

/// The findings of a project's text. `label` is the file name that they show.
pub fn audit(text: &str, label: &str) -> Result<Vec<Finding>, String> {
    let doc: Value = serde_json::from_str(text)
        .map_err(|e| format!("{label}: not a project file (JSON): {e}"))?;
    let entities = doc["entities"]
        .as_array()
        .ok_or_else(|| format!("{label}: no `entities` list; not a CamCraft project"))?;
    let kind = |e: &&Value, k: &str| e["kind"].as_str() == Some(k);
    // Keyed by name: CamCraft's tool names are unique in a project, so a repeat
    // would be a hand-edited file and the later one wins.
    let tools: BTreeMap<&str, &Value> = entities
        .iter()
        .filter(|e| kind(e, "tool"))
        .filter_map(|e| Some((e["name"].as_str()?, &e["tool"])))
        .collect();
    let mut out = Vec::new();
    let mut used: Vec<&str> = Vec::new();
    for e in entities.iter().filter(|e| kind(e, "operation")) {
        let op = e["name"].as_str().unwrap_or("(unnamed operation)");
        let Some(tool_name) = e["operation"]["tool"].as_str() else {
            continue;
        };
        used.push(tool_name);
        let params = e["operation"]["params"]
            .as_object()
            .and_then(|m| m.iter().next());
        match tools.get(tool_name) {
            None => out.push(build(label, missing_tool(op, tool_name))),
            Some(tool) => {
                out.extend(check_use(label, op, tool_name, tool, params.map(|p| p.1)));
                if let Some((kind, p)) = params {
                    out.extend(crate::speeds::check_op(label, op, tool_name, tool, kind, p));
                }
            }
        }
    }
    for (name, tool) in &tools {
        out.extend(check_tool(label, name, tool, used.contains(name)));
        out.extend(crate::speeds::check_tool(label, name, tool));
    }
    out.extend(duplicate_numbers(label, &tools));
    out.extend(crate::setup_ops::check(label, entities));
    out.sort_by_key(|f| (f.severity, f.rule_id.clone()));
    Ok(out)
}

fn missing_tool(op: &str, tool: &str) -> Spec<'static> {
    Spec {
        rule: "PRJ-TOOL-01",
        severity: Severity::WillFail,
        what: format!("operation `{op}` uses tool `{tool}`, which the project does not define"),
        detail: format!("operation {op}"),
        why: "Without the tool's geometry no toolpath or feed can be checked or posted for the operation.".into(),
        values: None,
        fixes: vec![("Add the tool to the project, or pick one that exists for the operation.", "A new tool needs its full geometry and cutting data.")],
    }
}

pub(crate) fn number(v: &Value, key: &str) -> Option<f64> {
    v[key].as_f64().filter(|x| x.is_finite())
}

/// Kinds that are not a rotating cutter with flutes (lathe, EDM, cutting-head
/// and probe tools). Every other kind, milling or drilling, needs a flute length.
/// Whole kind names are compared (CamCraft's snake_case `ToolKindDto`), never
/// substrings: `thread_mill`, `thread_mill_single` and `form_mill` are fluted
/// milling cutters and must not match `thread` or `form`. `bore` and `taper`
/// are kept as cutters; the catalog run in the decision file confirms that.
const NOT_FLUTED: [&str; 10] = [
    "turning",
    "groove",
    "thread",
    "form",
    "probe",
    "torch",
    "waterjet",
    "laser",
    "electrode",
    "wire",
];

pub(crate) fn is_cutter(tool: &Value) -> bool {
    tool["kind"]
        .as_str()
        .is_some_and(|k| !NOT_FLUTED.contains(&k))
}

fn check_tool(label: &str, name: &str, tool: &Value, used: bool) -> Vec<Finding> {
    let mut out = Vec::new();
    if is_cutter(tool) {
        for key in ["diameter", "flute_len"] {
            if number(tool, key).is_none_or(|x| x <= 0.0) {
                out.push(build(label, Spec {
                    rule: "PRJ-TOOL-04",
                    severity: Severity::WillFail,
                    what: format!("tool `{name}` has no usable `{key}`"),
                    detail: format!("tool {name}"),
                    why: "Stepdown, feed and reach checks, and the tool picture, need the diameter and the flute length.".into(),
                    values: Some((number(tool, key).map_or("missing".into(), |x| x.to_string()), "greater than 0".into())),
                    fixes: vec![("Enter the value from the tool's data sheet.", "A wrong value is worse than a missing one: later checks trust it.")],
                }));
            }
        }
    }
    if !used {
        out.push(build(
            label,
            Spec {
                rule: "PRJ-TOOL-03",
                severity: Severity::Note,
                what: format!("tool `{name}` is defined but no operation uses it"),
                detail: format!("tool {name}"),
                why: "An unused tool takes a place in the magazine and a line in the setup sheet."
                    .into(),
                values: None,
                fixes: vec![(
                    "Remove the tool from the project.",
                    "Keep it if an operation will use it later.",
                )],
            },
        ));
    }
    out
}

fn duplicate_numbers(label: &str, tools: &BTreeMap<&str, &Value>) -> Vec<Finding> {
    let mut by_number: BTreeMap<i64, Vec<&str>> = BTreeMap::new();
    for (name, t) in tools {
        if let Some(n) = t["number"].as_i64() {
            by_number.entry(n).or_default().push(name);
        }
    }
    by_number
        .into_iter()
        .filter(|(_, names)| names.len() > 1)
        .map(|(n, names)| {
            build(label, Spec {
                rule: "PRJ-TOOL-02",
                severity: Severity::WillFail,
                what: format!("tools {} share the tool number T{n}", names.join(", ")),
                detail: format!("tools {}", names.join(", ")),
                why: "The control picks a tool by its number; with two tools on one number, the wrong one can be called.".into(),
                values: Some((format!("{} tools on T{n}", names.len()), "1 tool per number".into())),
                fixes: vec![("Give each tool its own number.", "The program and the magazine list change with the numbers.")],
            })
        })
        .collect()
}

fn check_use(
    label: &str,
    op: &str,
    tool_name: &str,
    tool: &Value,
    params: Option<&Value>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let Some(p) = params else { return out };
    if let (Some(step), Some(flute)) = (number(p, "stepdown"), number(tool, "flute_len"))
        && flute > 0.0
        && step > flute
    {
        out.push(build(label, Spec {
                rule: "PRJ-OPS-01",
                severity: Severity::WillFail,
                what: format!("operation `{op}` steps down deeper than the flutes of `{tool_name}` are long"),
                detail: format!("operation {op}, tool {tool_name}"),
                why: "Only the flutes cut; a deeper pass drives the shank into the work, which rubs and can break the tool.".into(),
                values: Some((format!("stepdown {step}"), format!("flute length {flute}"))),
                fixes: vec![
                    ("Lower the stepdown to at most the flute length.", "More passes, so more time."),
                    ("Use a tool with longer flutes.", "A longer tool is less stiff."),
                ],
            }));
    }
    out
}
