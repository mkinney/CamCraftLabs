//! MCP server on stdio (JSON-RPC 2.0, one message per line, no SDK): tools `analyze_part`,
//! `render_findings`, `apply_fix` (mcp_fix.rs), `list_machines` and `list_materials`.
//! Provenance: Model Context Protocol, public specification (initialize, tools/list, tools/call),
//! revisions 2024-11-05 and 2025-06-18. The handshake answers the revision the client asks for
//! when the server speaks it, because CamCraft's external MCP client accepts 2025-06-18 only
//! (read at e53f0e647: crates/app/src/mcp/external_client.rs).

use crate::page::html;
use crate::render::{View, svg};
use crate::settings::{Settings, parse_directions};
use crate::text::{t, tr};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// The revision this server answers with when the client asks for one it does not speak.
const DEFAULT_PROTOCOL: &str = "2025-06-18";
/// The protocol revisions this server speaks; a client asking for one of them gets it back.
const SPEAKS: [&str; 2] = [DEFAULT_PROTOCOL, "2024-11-05"];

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
    let id = req.get("id").cloned()?; // a message without an id is a notification
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let reply = match method {
        "initialize" => {
            let asked = req
                .pointer("/params/protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PROTOCOL);
            let version = if SPEAKS.contains(&asked) {
                asked
            } else {
                DEFAULT_PROTOCOL
            };
            ok(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "machinability", "version": env!("CARGO_PKG_VERSION") }
                }),
            )
        }
        "ping" => ok(id, json!({})),
        "tools/list" => ok(
            id,
            json!({ "tools": [tool_def(), render_def(), crate::mcp_fix::apply_fix_def(tool_def()), machines_def(), materials_def()] }),
        ),
        "tools/call" => {
            let p = req.get("params").cloned().unwrap_or(Value::Null);
            let args = p.get("arguments").cloned().unwrap_or(Value::Null);
            let result = match p.get("name").and_then(Value::as_str) {
                Some("analyze_part") => analyze_part(&args),
                Some("render_findings") => render_findings(&args),
                Some("apply_fix") => crate::mcp_fix::apply_fix(&args),
                Some("list_machines") => list_machines(&args),
                Some("list_materials") => list_materials(&args),
                _ => return Some(error(id, -32602, t("mcp.error.tool"))),
            };
            match result {
                Ok(text) => ok(
                    id,
                    json!({ "content": [{ "type": "text", "text": text }], "isError": false }),
                ),
                Err(e) => ok(
                    id,
                    json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
                ),
            }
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

fn tool_def() -> Value {
    json!({
        "name": "analyze_part",
        "description": t("mcp.analyze_part.about"),
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": t("mcp.input.path") },
                "directions": { "description": t("mcp.input.directions"), "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] },
                "tool_min_radius": { "type": "number", "description": t("mcp.input.tool_min_radius") },
                "min_drill": { "type": "number", "minimum": 0, "description": t("mcp.input.min_drill") },
                "stock": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3, "description": t("mcp.input.stock") },
                "travel": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3, "description": t("mcp.input.travel") },
                "workholding_height": { "type": "number", "description": t("mcp.input.workholding_height") },
                "vise_width": { "type": "number", "minimum": 0, "description": t("mcp.input.vise_width") },
                "tool_length": { "type": "number", "description": t("mcp.input.tool_length") },
                "machine": { "type": "string", "description": t("mcp.input.machine") },
                "material": { "type": "string", "description": t("mcp.input.material") },
                "coolant": { "type": "string", "enum": ["flood", "mist", "air", "none"], "description": t("mcp.input.coolant") },
                "threads": { "type": "array", "items": { "type": "string" }, "description": t("mcp.input.threads") },
                "bored_holes": { "type": "array", "items": { "type": "integer", "minimum": 0 }, "description": t("mcp.input.bored_holes") },
                "finish": { "description": crate::finish::mcp_description(), "oneOf": [{ "type": "string" }, { "type": "number" }] },
                "hardened": { "type": "boolean", "description": t("mcp.input.hardened") },
                "square_fit": { "type": "boolean", "description": t("mcp.input.square_fit") },
                "seal_faces": { "type": "array", "items": { "type": "integer", "minimum": 0 }, "description": t("mcp.input.seal_faces") },
                "own": { "type": "array", "items": { "type": "string", "enum": crate::other_ways::OWN }, "description": t("mcp.input.own") },
                "prototype": { "type": "boolean", "description": t("mcp.input.prototype") }
            },
            "required": ["path"]
        }
    })
}

fn render_def() -> Value {
    let mut d = tool_def();
    d["name"] = json!("render_findings");
    d["description"] = json!(t("mcp.render_findings.about"));
    d["inputSchema"]["properties"]["view"] = json!({ "type": "string", "enum": ["iso", "iso-back", "top", "bottom", "front", "back", "left", "right"], "description": t("mcp.input.view") });
    d["inputSchema"]["properties"]["format"] =
        json!({ "type": "string", "enum": ["svg", "html"], "description": t("mcp.input.format") });
    d
}

fn machines_def() -> Value {
    json!({
        "name": "list_machines",
        "description": t("mcp.list_machines.about"),
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": t("mcp.list_machines.query") }
            }
        }
    })
}

fn list_machines(args: &Value) -> Result<String, String> {
    let q = args.get("query").and_then(Value::as_str).unwrap_or("");
    let list = crate::specs::listed(&crate::machines::search(q)?)?;
    serde_json::to_string_pretty(&list).map_err(|e| tr!("mcp.error.machines", error = e))
}

fn materials_def() -> Value {
    json!({
        "name": "list_materials",
        "description": t("mcp.list_materials.about"),
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": t("mcp.list_materials.query") }
            }
        }
    })
}

fn list_materials(args: &Value) -> Result<String, String> {
    let q = args.get("query").and_then(Value::as_str).unwrap_or("");
    let list = crate::material_list::search(q)?;
    serde_json::to_string_pretty(&list).map_err(|e| tr!("mcp.error.materials", error = e))
}

fn render_findings(args: &Value) -> Result<String, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| tr!("mcp.required", input = "path"))?;
    let view = View::parse(args.get("view").and_then(Value::as_str).unwrap_or("iso"))?;
    let s = settings_from(args)?;
    let (b, a) = crate::analyze_with_brep(path, &s)?;
    match args.get("format").and_then(Value::as_str).unwrap_or("svg") {
        "svg" => Ok(svg(&b, &a, view)),
        "html" => Ok(html(&b, &a)),
        other => Err(tr!("mcp.format", format = other)),
    }
}

fn triple(v: &Value, name: &str) -> Result<Option<[f64; 3]>, String> {
    let Some(a) = v.get(name).filter(|x| !x.is_null()) else {
        return Ok(None);
    };
    let n: Vec<f64> = a
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    match n.as_slice() {
        [x, y, z] => Ok(Some([*x, *y, *z])),
        _ => Err(tr!("mcp.triple", input = name)),
    }
}

pub fn settings_from(args: &Value) -> Result<Settings, String> {
    let mut s = Settings::default();
    match args.get("directions") {
        Some(Value::String(t)) => s.directions = parse_directions(t)?,
        Some(Value::Array(a)) => {
            let words: Vec<&str> = a.iter().filter_map(Value::as_str).collect();
            s.directions = parse_directions(&words.join(","))?;
        }
        _ => {}
    }
    if let Some(r) = args.get("tool_min_radius").and_then(Value::as_f64) {
        if r <= 0.0 {
            return Err(tr!("mcp.above_zero", input = "tool_min_radius"));
        }
        s.tool_min_radius = r;
    }
    let size = |name| {
        triple(args, name)?
            .map(|v| crate::settings::size(name, v))
            .transpose()
    };
    s.stock = size("stock")?;
    s.travel = size("travel")?;
    for name in [
        "workholding_height",
        "tool_length",
        "min_drill",
        "vise_width",
    ] {
        let Some(v) = args.get(name).filter(|x| !x.is_null()) else {
            continue;
        };
        let x = v
            .as_f64()
            .ok_or_else(|| tr!("mcp.number_mm", input = name))?;
        let x = crate::settings::length(name, x)?;
        match name {
            "tool_length" => s.tool_length = Some(x),
            "min_drill" => s.min_drill = x,
            "vise_width" => s.vise_width = x,
            _ => s.workholding_height = Some(x),
        }
    }
    let mut machine_coolant = None;
    if let Some(m) = args.get("machine").filter(|x| !x.is_null()) {
        let m = m.as_str().ok_or(t("mcp.machine"))?;
        if s.travel.is_some() {
            return Err(t("mcp.machine_and_travel").into());
        }
        let m = crate::machines::lookup(m)?;
        s.travel = Some(m.travel_mm);
        machine_coolant = m.coolant;
        // A machine with specs: its manual facts, cited in the findings (CamCraftLabs#572).
        crate::specs::pick(&mut s, &m.id)?;
    }
    let given = match args.get("coolant").filter(|x| !x.is_null()) {
        Some(c) => Some(crate::coolant::parse(c.as_str().ok_or(t("mcp.coolant"))?)?),
        None => None,
    };
    s.coolant = crate::machines::coolant_for(machine_coolant, given);
    if let Some(m) = args.get("material").and_then(Value::as_str) {
        crate::material::lookup(m)?;
        s.material = m.to_string();
    }
    if let Some(list) = args.get("threads").filter(|x| !x.is_null()) {
        let list = list.as_array().ok_or(t("mcp.threads"))?;
        for thread in list {
            let thread = thread.as_str().ok_or(t("mcp.thread"))?;
            s.threads.push(crate::settings::parse_thread(thread)?);
        }
    }
    if let Some(list) = args.get("bored_holes").filter(|v| !v.is_null()) {
        s.bored_holes = list
            .as_array()
            .ok_or(t("mcp.bored_holes"))?
            .iter()
            .map(|v| {
                v.as_u64()
                    .and_then(|id| usize::try_from(id).ok())
                    .ok_or(t("mcp.bored_hole"))
            })
            .collect::<Result<_, _>>()?;
    }
    match args.get("finish") {
        None | Some(Value::Null) => {}
        Some(Value::String(t)) => s.finish_ra = crate::finish::parse(t)?,
        Some(Value::Number(n)) => {
            s.finish_ra = crate::finish::parse(&n.to_string())?;
        }
        Some(_) => {
            return Err(t("mcp.finish").into());
        }
    }
    match args.get("hardened") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => s.hardened = *b,
        Some(_) => return Err(t("mcp.hardened").into()),
    }
    match args.get("square_fit") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => s.square_fit = Some(*b),
        Some(_) => return Err(t("mcp.square_fit").into()),
    }
    if let Some(list) = args.get("seal_faces").filter(|v| !v.is_null()) {
        let id = |v: &Value| v.as_u64().and_then(|id| usize::try_from(id).ok());
        s.seal_faces = list
            .as_array()
            .and_then(|l| l.iter().map(id).collect())
            .ok_or(t("mcp.seal_faces"))?;
    }
    if let Some(list) = args.get("own").filter(|v| !v.is_null()) {
        let words = list.as_array().map(|a| a.iter().map(Value::as_str));
        let words: Option<Vec<&str>> = words.and_then(Iterator::collect);
        s.own = crate::other_ways::parse_own(&words.ok_or(t("mcp.own"))?.join(","))?;
    }
    match args.get("prototype") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => s.prototype = *b,
        Some(_) => return Err(t("mcp.prototype").into()),
    }
    Ok(s)
}

fn analyze_part(args: &Value) -> Result<String, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| tr!("mcp.required", input = "path"))?;
    let s = settings_from(args)?;
    let a = crate::analyze_file(path, &s)?;
    serde_json::to_string_pretty(&a).map_err(|e| tr!("mcp.error.result", error = e))
}
