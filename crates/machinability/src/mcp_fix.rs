//! The MCP tool `apply_fix` (CamCraftLabs#264): the CLI's `machinability fix` for an agent.
//! Provenance: Model Context Protocol, public specification (tools/call); our own tool.

use crate::apply::{apply_file, is_design};
use crate::fix::{Pick, SHARP_CORNER};
use crate::mcp::settings_from;
use crate::relief::{Options, ROUND, Shape};
use crate::relief_apply::relieve_file;
use crate::text::{t, tr};
use serde_json::{Value, json};

pub fn apply_fix_def(mut d: Value) -> Value {
    d["name"] = json!("apply_fix");
    d["description"] = json!(t("mcp.apply_fix.about"));
    let p = &mut d["inputSchema"]["properties"];
    p["path"] = json!({ "type": "string", "description": t("mcp.apply_fix.path") });
    p["rule"] =
        json!({ "type": "string", "enum": [SHARP_CORNER], "description": t("mcp.apply_fix.rule") });
    p["radius"] = json!({ "type": "number", "description": t("mcp.apply_fix.radius") });
    p["shape"] = json!({ "type": "string", "enum": [ROUND, Shape::Diagonal.id(), Shape::Side.id()], "description": t("mcp.apply_fix.shape") });
    p["wall"] = json!({ "type": "string", "description": t("mcp.apply_fix.wall") });
    p["findings"] = json!({ "type": "array", "items": { "type": "integer", "minimum": 1 }, "description": t("mcp.apply_fix.findings") });
    p["like"] = json!({ "type": "integer", "minimum": 1, "description": t("mcp.apply_fix.like") });
    p["out"] = json!({ "type": "string", "description": t("mcp.apply_fix.out") });
    p["save"] = json!({ "type": "string", "description": t("mcp.apply_fix.save") });
    d["inputSchema"]["required"] = json!(["path", "rule", "out"]);
    d
}

fn text(args: &Value, name: &str) -> Option<String> {
    args.get(name).and_then(Value::as_str).map(String::from)
}

fn needed(args: &Value, name: &str) -> Result<String, String> {
    text(args, name).ok_or_else(|| tr!("mcp.required", input = name))
}

fn pick(args: &Value) -> Result<Pick, String> {
    let list = args.get("findings").filter(|x| !x.is_null());
    let like = args.get("like").filter(|x| !x.is_null());
    match (list, like) {
        (Some(_), Some(_)) => Err(t("mcp.findings_and_like").into()),
        (Some(l), None) => {
            let ns = l
                .as_array()
                .ok_or(t("mcp.findings"))?
                .iter()
                .map(|x| x.as_u64().map(|n| n as usize).ok_or(t("mcp.finding")))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Pick::Numbers(ns))
        }
        (None, Some(n)) => Ok(Pick::Like(n.as_u64().ok_or(t("mcp.like"))? as usize)),
        (None, None) => Ok(Pick::All),
    }
}

pub fn apply_fix(args: &Value) -> Result<String, String> {
    let path = needed(args, "path")?;
    let rule = needed(args, "rule")?;
    let out = needed(args, "out")?;
    let radius = match args.get("radius").filter(|x| !x.is_null()) {
        Some(r) => Some(
            r.as_f64()
                .ok_or_else(|| tr!("mcp.number_mm", input = "radius"))?,
        ),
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
    let (shape, wall) = (text(args, "shape"), text(args, "wall"));
    let relief = Options::parse(shape.as_deref(), wall.as_deref(), radius)?;
    let done = match relief.filter(|_| rule == SHARP_CORNER) {
        Some(o) => relieve_file(&path, &s, &pick, &o, save.is_some())?,
        None => apply_file(&path, &s, &rule, &pick, radius, save.is_some())?,
    };
    std::fs::write(&out, &done.step).map_err(|e| format!("{out}: {e}"))?;
    if let (Some(p), Some(bytes)) = (&save, &done.design) {
        std::fs::write(p, bytes).map_err(|e| format!("{p}: {e}"))?;
    }
    let v = json!({ "out": out, "save": save, "outcome": done.outcome, "left": done.left, "script": done.script });
    serde_json::to_string_pretty(&v).map_err(|e| tr!("mcp.error.result", error = e))
}
