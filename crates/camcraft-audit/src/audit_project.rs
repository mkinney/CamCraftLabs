//! `audit_project`: checks of a `.camproj` project file and, when the posted
//! program is given with it, of that program against the project. Every
//! limit here is the project's own data (the tool that the operation names,
//! the stock, the cached moves), so the finding cites that data, not a
//! handbook. Provenance: our own checks; the file layout is read from
//! CamCraft's catalog projects (`entities` with `kind` operation, tool,
//! stock, wcs, setup).

use std::collections::BTreeMap;

use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use serde_json::Value;

use crate::heights::Frames;
use crate::posted::OpHeights;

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

/// The findings of a project's text. `label` is the file name that they
/// show. `nc` is the text and the file name of the program the project
/// posted, when it is given: the posted-output checks then run against it.
pub fn audit(text: &str, label: &str, nc: Option<(&str, &str)>) -> Result<Vec<Finding>, String> {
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
    let mut frames = Frames::new(entities);
    let machine = crate::machine::Machine::from_doc(&doc);
    let mut out = Vec::new();
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    let mut op_heights: Vec<OpHeights> = Vec::new();
    for e in entities.iter().filter(|e| kind(e, "operation")) {
        let op = e["name"].as_str().unwrap_or("(unnamed operation)");
        let params = e["operation"]["params"]
            .as_object()
            .and_then(|m| m.iter().next());
        // A suppressed operation is left out of the program on purpose.
        if let Some((kind, p)) = params.filter(|_| !crate::op_rules::suppressed(e)) {
            op_heights.push(OpHeights {
                name: e["name"].as_str().unwrap_or("").to_string(),
                kind: kind.to_string(),
                clearance: frames.height(&p["clearance_z"]),
                has_retract: kind == "finish3d" || p.get("retract_z").is_some(),
                radius: e["operation"]["tool"]
                    .as_str()
                    .and_then(|t| number(tools.get(t)?, "diameter"))
                    .map(|d| d / 2.0),
            });
        }
        if let Some((kind, p)) = params {
            if let Some(tool) = e["operation"]["tool"].as_str().and_then(|t| tools.get(t)) {
                out.extend(reach(label, op, kind, p, tool, &frames));
            }
            if let Some(m) = &machine {
                out.extend(m.check_op(label, op, p));
            }
        }
        let Some(tool_name) = e["operation"]["tool"].as_str() else {
            continue;
        };
        *used.entry(tool_name).or_default() += 1;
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
        out.extend(check_tool(label, name, tool, used.contains_key(name)));
        out.extend(crate::speeds::check_tool(label, name, tool));
    }
    out.extend(duplicate_numbers(label, &tools));
    if let Some(m) = &machine {
        out.extend(m.check_tools(label, &tools));
    }
    out.extend(crate::setup_ops::check(label, entities, &doc));
    out.extend(crate::sanity::check(label, entities, &frames));
    let ordered = crate::op_rules::in_order(entities, &tools);
    let several = entities.iter().filter(|e| kind(e, "setup")).count() > 1;
    out.extend(crate::op_rules::check(label, &ordered, &frames, several));
    out.extend(crate::envelope::check(label, &doc, entities, &ordered));
    if let Some((nc_text, nc_label)) = nc {
        let prog = crate::nc::read(nc_text);
        // A mirrored program is not in the frame of the block (PRJ-NC-04).
        if crate::machine::mirrored(&doc, entities) {
            frames.block = None;
        }
        out.extend(crate::posted::check(
            label,
            nc_label,
            &prog,
            &frames,
            &op_heights,
            crate::program_checks::project_units(&doc),
            crate::program_checks::project_program(&doc),
        ));
    }
    out.sort_by_key(|f| (f.severity, f.rule_id.clone()));
    Ok(out)
}

/// The 2D operation kinds whose `top_z` and `bottom_z` bound how deep the
/// tool goes into the work: the reach of the tool is the difference. The 3D
/// kinds are not here: their Z range follows a surface, and a form tool's
/// flute length is not its reach there.
const TOOL2D: [&str; 9] = [
    "adaptive2_d",
    "pocket",
    "contour",
    "slot",
    "trochoidal_slot",
    "circular",
    "deburr",
    "engrave",
    "trace",
];

/// A 2D operation that reaches deeper than the flutes of its tool are long
/// (PRJ-TOOL-05): the shank or the holder would run into the work.
fn reach(
    label: &str,
    op: &str,
    kind: &str,
    prm: &Value,
    tool: &Value,
    frames: &Frames,
) -> Vec<Finding> {
    if !TOOL2D.contains(&kind) {
        return Vec::new();
    }
    let (Some(top), Some(bot)) = (
        frames.height(&prm["top_z"]),
        frames.height(&prm["bottom_z"]),
    ) else {
        return Vec::new();
    };
    let Some(flute) = number(tool, "flute_len").filter(|x| *x > 0.0) else {
        return Vec::new();
    };
    let depth = top - bot;
    if depth <= flute + 1e-9 {
        return Vec::new();
    }
    vec![build(label, Spec {
        rule: "PRJ-TOOL-05",
        severity: Severity::WillFail,
        what: format!(
            "operation `{op}` reaches {depth:.3} deep, more than the flutes of its tool are long ({flute})"
        ),
        detail: format!("operation {op}"),
        why: "Only the flutes reach the cut; a depth below the flute length drives the shank or the holder into the work, which rubs, burns the tool and can break it.".into(),
        values: Some((
            format!("reach {depth:.3} (top {top:.3} to bottom {bot:.3})"),
            format!("flute length {flute}"),
        )),
        fixes: vec![
            ("Use a tool whose flutes reach the depth.", "A longer tool is less stiff."),
            ("Split the depth into operations that each stay within the flute length, with a deeper stock allowed between them.", "More setups or more passes."),
        ],
    })]
}

/// The entity an operation cuts: the name its `src` carries. The project
/// writes it in three forms (CamCraft's catalog shows all three): the bare
/// name, `src.entity` as a name or as `{name: ...}`, and
/// `src.selection.items[].entity`.
pub(crate) fn src_name(op: &Value) -> Option<&str> {
    let src = &op["operation"]["src"];
    if let Some(s) = src.as_str() {
        return Some(s);
    }
    if let Some(s) = src["entity"].as_str() {
        return Some(s);
    }
    if let Some(s) = src["entity"]["name"].as_str() {
        return Some(s);
    }
    src["selection"]["items"]
        .as_array()?
        .iter()
        .find_map(|it| it["entity"].as_str())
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // The catalog writes the source of an operation in three shapes; one
    // test per shape, so the part-outside and order checks cannot silently
    // skip an operation (the old reader read only `src.entity.name`).
    #[test]
    fn src_name_reads_every_shape_the_catalog_writes() {
        let bare: Value = json!({ "operation": { "src": "Stock1" } });
        assert_eq!(src_name(&bare), Some("Stock1"));
        let entity: Value = json!({ "operation": { "src": { "entity": "Stock1" } } });
        assert_eq!(src_name(&entity), Some("Stock1"));
        let entity_dict: Value =
            json!({ "operation": { "src": { "entity": { "name": "Stock1" } } } });
        assert_eq!(src_name(&entity_dict), Some("Stock1"));
        let selection: Value = json!({ "operation": { "src": { "selection": { "items": [
            { "entity": "Stock1" }
        ] } } } });
        assert_eq!(src_name(&selection), Some("Stock1"));
        let none: Value = json!({ "operation": {} });
        assert_eq!(src_name(&none), None);
    }
}
