//! `audit_project` rules for feeds and speeds, and for the width of a cut.
//! Provenance: our own checks on the project's own data. The relation of spindle
//! speed, feed per tooth and table feed (`vf = fz * z * n`) is the published record
//! `spindle-speed-feed` in `data/formulas/formulas.jsonl` (Machinery's Handbook,
//! Industrial Press; Fitzpatrick, Machining and CNC Technology). The file layout
//! is read from CamCraft's catalog projects.

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, is_cutter, number};

/// Milling kinds with flutes: the feed per tooth needs their flute count.
const FLUTED_MILLS: [&str; 5] = ["end_mill", "ball_nose", "bull_nose", "taper", "thread_mill"];

/// Operations whose `stepover` is the distance between passes or the radial
/// width of cut. A stepover above the diameter leaves a strip that no pass cuts.
const STEPOVER_KINDS: [&str; 11] = [
    "pocket",
    "adaptive2_d",
    "face",
    "slot",
    "circular",
    "pocket3d",
    "finish3d",
    "flow5d",
    "swarf",
    "rotary_parallel",
    "rotary_offset",
];

const FORMULA: &str = "data/formulas/formulas.jsonl record spindle-speed-feed (Machinery's Handbook; Fitzpatrick, Machining and CNC Technology)";

/// Replaces the source of a finding with a published record.
fn cite(mut f: Finding, source: &str) -> Finding {
    f.why.source.document = Some(source.into());
    f
}

fn shown(v: Option<f64>) -> String {
    v.map_or("missing".into(), |x| x.to_string())
}

/// Spindle speed and feed of a cutter, and the flute count of a milling cutter.
pub fn check_tool(label: &str, name: &str, tool: &Value) -> Vec<Finding> {
    let mut out = Vec::new();
    if !is_cutter(tool) {
        return out;
    }
    for (key, what) in [("rpm", "spindle speed"), ("feed", "feed")] {
        let v = number(tool, key);
        if v.is_none_or(|x| x <= 0.0) {
            out.push(cite(build(label, Spec {
                rule: "PRJ-FS-01",
                severity: Severity::WillFail,
                what: format!("tool `{name}` has no usable {what} (`{key}`)"),
                detail: format!("tool {name}"),
                why: format!("The speed and the feed of an operation start from the tool's data; with no {what} the program has no value to use, or a zero that stops the cut."),
                values: Some((shown(v), "greater than 0".into())),
                fixes: vec![("Enter the value from the tool's data sheet or from your cutting data for the material.", "A value that is too high breaks the tool; too low rubs and wears it.")],
            }), FORMULA));
        }
    }
    let kind = tool["kind"].as_str().unwrap_or("");
    let z = number(tool, "flutes");
    if FLUTED_MILLS.contains(&kind) && z.is_none_or(|x| x < 1.0) {
        out.push(cite(build(label, Spec {
            rule: "PRJ-FS-02",
            severity: Severity::Costly,
            what: format!("milling tool `{name}` has no flute count (`flutes`)"),
            detail: format!("tool {name}"),
            why: "The table feed is the feed per tooth times the number of teeth times the spindle speed; without the flute count the feed cannot be checked or set from a chip load.".into(),
            values: Some((shown(z), "1 or more".into())),
            fixes: vec![("Enter the number of flutes from the tool's data sheet.", "None; it is a fact of the tool.")],
        }), FORMULA));
    }
    out
}

/// The feeds of one operation, and its stepover against the tool's diameter.
pub fn check_op(
    label: &str,
    op: &str,
    tool_name: &str,
    tool: &Value,
    params_kind: &str,
    p: &Value,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for key in ["feed", "plunge_feed"] {
        if let Some(v) = p.get(key).filter(|v| !v.is_null()) {
            let x = v.as_f64().filter(|x| x.is_finite());
            if x.is_none_or(|x| x <= 0.0) {
                out.push(build(label, Spec {
                    rule: "PRJ-FS-03",
                    severity: Severity::WillFail,
                    what: format!("operation `{op}` has no usable `{key}`"),
                    detail: format!("operation {op}"),
                    why: "A feed of zero or less is not a motion at feed rate; the post writes it as is and the control stops with an alarm or does not move.".into(),
                    values: Some((x.map_or("not a number".into(), |x| x.to_string()), "greater than 0".into())),
                    fixes: vec![("Set the feed from the tool's data or from your cutting data.", "The feed decides the time and the tool load.")],
                }));
            }
        }
    }
    if STEPOVER_KINDS.contains(&params_kind)
        && let (Some(step), Some(d)) = (number(p, "stepover"), number(tool, "diameter"))
        && d > 0.0
        && step > d
    {
        out.push(build(label, Spec {
            rule: "PRJ-OPS-03",
            severity: Severity::Costly,
            what: format!("operation `{op}` steps over more than the diameter of `{tool_name}`"),
            detail: format!("operation {op}, tool {tool_name}"),
            why: "Neighbouring passes are further apart than the cutter is wide, so a strip between them is not cut.".into(),
            values: Some((format!("stepover {step}"), format!("tool diameter {d}"))),
            fixes: vec![
                ("Lower the stepover to less than the diameter (usually well less, for the load).", "More passes, so more time."),
                ("Use a larger tool.", "A larger tool may not fit the smallest feature."),
            ],
        }));
    }
    out
}
