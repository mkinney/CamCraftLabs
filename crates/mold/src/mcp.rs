//! MCP server on stdio (JSON-RPC 2.0, one message per line, no SDK): tool `check_part`.
//! Provenance: Model Context Protocol, public specification (initialize, tools/list, tools/call);
//! the same shape as machinability's server.

use crate::catalog::{t, tr};
use crate::settings::{
    Settings, parse_point, parse_pull, parse_side_actions, parse_snap_arms, parse_texture,
};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

const PROTOCOL: &str = "2024-11-05";

pub fn serve(input: impl BufRead, mut out: impl Write) -> Result<(), String> {
    for line in input.lines() {
        let line = line.map_err(|e| tr!("mcp.stdin", error = e))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle(&line) {
            writeln!(out, "{reply}").map_err(|e| tr!("mcp.stdout", error = e))?;
            out.flush().map_err(|e| tr!("mcp.stdout", error = e))?;
        }
    }
    Ok(())
}

/// One request line to one reply line (none for a notification).
pub fn handle(line: &str) -> Option<String> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return Some(error(
                Value::Null,
                -32700,
                &tr!("mcp.error.parse", error = e),
            ));
        }
    };
    let id = req.get("id").cloned()?;
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let reply = match method {
        "initialize" => ok(
            id,
            json!({
                "protocolVersion": PROTOCOL,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "mold", "version": env!("CARGO_PKG_VERSION") }
            }),
        ),
        "ping" => ok(id, json!({})),
        "tools/list" => ok(id, json!({ "tools": [tool_def()] })),
        "tools/call" => {
            let p = req.get("params").cloned().unwrap_or(Value::Null);
            let args = p.get("arguments").cloned().unwrap_or(Value::Null);
            let result = match p.get("name").and_then(Value::as_str) {
                Some("check_part") => check_part(&args),
                _ => return Some(error(id, -32602, t("mcp.error.tool"))),
            };
            let (text, is_error) = match result {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            };
            ok(
                id,
                json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }),
            )
        }
        _ => error(id, -32601, t("mcp.error.method")),
    };
    Some(reply)
}

fn ok(id: Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

fn error(id: Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

/// The ids of the rules of the part check, for the tool's description. The table is built in and
/// tested, so a table that does not read only leaves the list out.
fn part_rules() -> String {
    crate::rules::rules()
        .map(|r| {
            let ids: Vec<&str> = r.part_check().map(|(id, _)| id).collect();
            ids.join(", ")
        })
        .unwrap_or_default()
}

fn tool_def() -> Value {
    json!({
        "name": "check_part",
        "description": tr!("mcp.check_part.about", rules = part_rules()),
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": t("mcp.input.path") },
                "pull": { "description": t("mcp.input.pull"), "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }] },
                "parting": { "type": "number", "description": t("mcp.input.parting") },
                "process": { "type": "string", "description": t("mcp.input.process") },
                "material": { "type": "string", "description": t("mcp.input.material") },
                "hardness": { "type": "number", "description": t("mcp.input.hardness") },
                "texture_depth": { "type": "number", "description": t("mcp.input.texture_depth") },
                "texture_faces": { "type": "array", "items": { "type": "integer" }, "description": t("mcp.input.texture_faces") },
                "gates": { "type": "array", "items": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }, "description": t("mcp.input.gates") },
                "cosmetic_faces": { "type": "array", "items": { "type": "integer" }, "description": t("mcp.input.cosmetic_faces") },
                "load_faces": { "type": "array", "items": { "type": "integer" }, "description": t("mcp.input.load_faces") },
                "shutoff_faces": { "type": "array", "items": { "type": "integer" }, "description": t("mcp.input.shutoff_faces") },
                "glass_filled": { "type": "boolean", "description": t("mcp.input.glass_filled") },
                "threaded_faces": { "type": "array", "items": { "type": "integer" }, "description": t("mcp.input.threaded_faces") },
                "side_actions": { "description": t("mcp.input.side_actions"), "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] },
                "snap_arms": { "description": t("mcp.input.snap_arms"), "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] },
                "threads": { "type": "string", "description": t("mcp.input.threads") },
                "flow_leaders": { "type": "array", "items": { "type": "integer" }, "description": t("mcp.input.flow_leaders") },
                "hinges": { "type": "array", "items": { "type": "array", "items": { "type": "integer" } }, "description": t("mcp.input.hinges") },
            },
            "required": ["path"]
        }
    })
}

pub fn settings_from(args: &Value) -> Result<Settings, String> {
    let mut s = Settings::default();
    match args.get("pull") {
        Some(Value::String(t)) => s.pull = parse_pull(t)?,
        Some(Value::Array(a)) => {
            let n: Vec<String> = a
                .iter()
                .map(|x| x.as_f64().map(|v| v.to_string()).ok_or(t("mcp.pull.three")))
                .collect::<Result<_, _>>()?;
            s.pull = parse_pull(&n.join(","))?;
        }
        Some(Value::Null) | None => {}
        Some(_) => return Err(t("mcp.pull").into()),
    }
    if let Some(v) = args.get("parting").filter(|v| !v.is_null()) {
        let p = v
            .as_f64()
            .filter(|p| p.is_finite())
            .ok_or_else(|| tr!("mcp.number_mm", input = "parting"))?;
        s.parting = Some(p);
    }
    let process = args.get("process").and_then(Value::as_str);
    let material = args.get("material").and_then(Value::as_str);
    let (p, m) = crate::settings::process_and_material(process, material)?;
    s.process = p;
    s.material = m;
    if let Some(v) = args.get("texture_depth").filter(|v| !v.is_null()) {
        let d = v
            .as_f64()
            .ok_or_else(|| tr!("mcp.number_mm", input = "texture_depth"))?;
        let (d, _) = parse_texture(&d.to_string())?;
        s.texture_depth = Some(d);
    }
    if let Some(v) = args.get("hardness").filter(|v| !v.is_null()) {
        let h = v.as_f64().ok_or(t("mcp.hardness"))?;
        s.hardness = Some(crate::rubber::valid_hardness(h)?);
    }
    s.texture_faces = face_ids(args, "texture_faces")?;
    s.cosmetic_faces = face_ids(args, "cosmetic_faces")?;
    s.load_faces = face_ids(args, "load_faces")?;
    s.shutoff_faces = face_ids(args, "shutoff_faces")?;
    s.threaded_faces = face_ids(args, "threaded_faces")?;
    if let Some(v) = args.get("glass_filled").filter(|v| !v.is_null()) {
        s.glass_filled = v.as_bool().ok_or(t("mcp.glass_filled"))?;
    }
    if let Some(v) = args.get("hinges").filter(|v| !v.is_null()) {
        let bad = || t("mcp.hinges").to_string();
        for h in v.as_array().ok_or_else(bad)? {
            let one = serde_json::json!({ "h": h });
            s.hinges.push(face_ids(&one, "h").map_err(|_| bad())?);
        }
    }
    s.flow_leaders = face_ids(args, "flow_leaders")?;
    if let Some(v) = args.get("gates").filter(|v| !v.is_null()) {
        let bad = || t("mcp.gates").to_string();
        for g in v.as_array().ok_or_else(bad)? {
            let n: Vec<String> = g
                .as_array()
                .ok_or_else(bad)?
                .iter()
                .map(|x| x.as_f64().map(|v| v.to_string()).ok_or_else(bad))
                .collect::<Result<_, _>>()?;
            s.gates.push(parse_point(&n.join(","))?);
        }
    }
    if let Some(v) = args.get("threads").filter(|v| !v.is_null()) {
        let text = v.as_str().ok_or(t("mcp.threads"))?;
        s.threads = crate::thread::parse_threads(text)?;
    }
    match args.get("side_actions") {
        Some(Value::String(t)) => s.side_actions = parse_side_actions(t)?,
        Some(Value::Array(a)) => {
            for x in a {
                let way = x.as_str().ok_or(t("mcp.side_actions.each"))?;
                s.side_actions.extend(parse_side_actions(way)?);
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => return Err(t("mcp.side_actions").into()),
    }
    match args.get("snap_arms") {
        Some(Value::String(t)) => s.snap_arms = parse_snap_arms(t)?,
        Some(Value::Array(a)) => {
            for x in a {
                let arm = x.as_str().ok_or(t("mcp.snap_arms.each"))?;
                s.snap_arms.extend(parse_snap_arms(arm)?);
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => {
            return Err(t("mcp.snap_arms").into());
        }
    }
    Ok(s)
}

/// A list of face ids under `key`; empty when it is missing.
fn face_ids(args: &Value, key: &str) -> Result<Vec<usize>, String> {
    let Some(v) = args.get(key).filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    v.as_array()
        .ok_or_else(|| tr!("mcp.face_ids", input = key))?
        .iter()
        .map(|x| {
            x.as_u64()
                .map(|n| n as usize)
                .ok_or_else(|| tr!("mcp.face_ids.whole", input = key))
        })
        .collect()
}

fn check_part(args: &Value) -> Result<String, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| tr!("mcp.required", input = "path"))?;
    let s = settings_from(args)?;
    let c = crate::check_file(path, &s)?;
    serde_json::to_string_pretty(&c).map_err(|e| tr!("mcp.error.result", error = e))
}
