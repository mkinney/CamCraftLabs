//! The MCP tool `apply_fix` (CamCraftLabs#264): the CLI's `machinability fix` for an agent.
//! Provenance: Model Context Protocol, public specification (tools/call); our own tool.

use crate::apply::{apply_file, is_design};
use crate::fix::{Pick, SHARP_CORNER};
use crate::mcp::settings_from;
use serde_json::{Value, json};

pub fn apply_fix_def(mut d: Value) -> Value {
    d["name"] = json!("apply_fix");
    d["description"] = json!(
        "Apply fix: round the sharp inside corners that analyze_part found (rule MACH-SHARP-CORNER) with SolidCraft headless, check the changed part again, and write it. Gives the findings that are gone, those still there and any new ones, the scores and the volume change. A STEP file gets the changed STEP; a SolidCraft design also gets the changed design (.sc). Same settings as analyze_part."
    );
    let p = &mut d["inputSchema"]["properties"];
    p["path"] = json!({ "type": "string", "description": "Path of the .step, .stp, .solidcraft or .sc file to fix" });
    p["rule"] = json!({ "type": "string", "enum": [SHARP_CORNER], "description": "The rule whose findings to fix" });
    p["radius"] = json!({ "type": "number", "description": "Fillet radius in mm (default 1.3 x tool_min_radius, the rule's own fix text)" });
    p["findings"] = json!({ "type": "array", "items": { "type": "integer", "minimum": 1 }, "description": "Finding numbers to fix, from 1 in the order of analyze_part's findings (default: every finding of the rule)" });
    p["like"] = json!({ "type": "integer", "minimum": 1, "description": "Fix every finding of the same group as this finding number (same rule, measured value and limit)" });
    p["out"] = json!({ "type": "string", "description": "Path to write the changed STEP to" });
    p["save"] = json!({ "type": "string", "description": "Path to write the changed SolidCraft design to (default for a design: out with .sc)" });
    d["inputSchema"]["required"] = json!(["path", "rule", "out"]);
    d
}

fn text(args: &Value, name: &str) -> Option<String> {
    args.get(name).and_then(Value::as_str).map(String::from)
}

fn pick(args: &Value) -> Result<Pick, String> {
    let list = args.get("findings").filter(|x| !x.is_null());
    let like = args.get("like").filter(|x| !x.is_null());
    match (list, like) {
        (Some(_), Some(_)) => Err("give findings or like, not both".into()),
        (Some(l), None) => {
            let ns = l
                .as_array()
                .ok_or("findings: give a list of numbers")?
                .iter()
                .map(|x| {
                    x.as_u64()
                        .map(|n| n as usize)
                        .ok_or("findings: whole numbers from 1")
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Pick::Numbers(ns))
        }
        (None, Some(n)) => Ok(Pick::Like(
            n.as_u64().ok_or("like: a finding number from 1")? as usize,
        )),
        (None, None) => Ok(Pick::All),
    }
}

pub fn apply_fix(args: &Value) -> Result<String, String> {
    let path = text(args, "path").ok_or("path is required")?;
    let rule = text(args, "rule").ok_or("rule is required")?;
    let out = text(args, "out").ok_or("out is required")?;
    let radius = match args.get("radius").filter(|x| !x.is_null()) {
        Some(r) => Some(r.as_f64().ok_or("radius: a number in mm")?),
        None => None,
    };
    let s = settings_from(args)?;
    let pick = pick(args)?;
    let save = text(args, "save").or_else(|| {
        is_design(&path).then(|| {
            let stem = out
                .strip_suffix(".step")
                .or_else(|| out.strip_suffix(".stp"))
                .unwrap_or(&out);
            format!("{stem}.sc")
        })
    });
    let done = apply_file(&path, &s, &rule, &pick, radius, save.is_some())?;
    std::fs::write(&out, &done.step).map_err(|e| format!("{out}: {e}"))?;
    if let (Some(p), Some(bytes)) = (&save, &done.design) {
        std::fs::write(p, bytes).map_err(|e| format!("{p}: {e}"))?;
    }
    let v = json!({ "out": out, "save": save, "outcome": done.outcome, "script": done.script });
    serde_json::to_string_pretty(&v).map_err(|e| format!("result json: {e}"))
}
