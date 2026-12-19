//! MCP server on stdio (JSON-RPC 2.0, one message per line, no SDK): tools `analyze_part`,
//! `render_findings`, `apply_fix` (mcp_fix.rs), `list_machines` and `list_materials`.
//! Provenance: Model Context Protocol, public specification (initialize, tools/list, tools/call),
//! revisions 2024-11-05 and 2025-06-18. The handshake answers the revision the client asks for
//! when the server speaks it, because CamCraft's external MCP client accepts 2025-06-18 only
//! (read at e53f0e647: crates/app/src/mcp/external_client.rs).

use crate::page::html;
use crate::render::{View, svg};
use crate::settings::{Settings, parse_directions};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// The revision this server answers with when the client asks for one it does not speak.
const DEFAULT_PROTOCOL: &str = "2025-06-18";
/// The protocol revisions this server speaks; a client asking for one of them gets it back.
const SPEAKS: [&str; 2] = [DEFAULT_PROTOCOL, "2024-11-05"];

pub fn serve(input: impl BufRead, mut out: impl Write) -> Result<(), String> {
    for line in input.lines() {
        let line = line.map_err(|e| format!("stdin: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle(&line) {
            writeln!(out, "{reply}").map_err(|e| format!("stdout: {e}"))?;
            out.flush().map_err(|e| format!("stdout: {e}"))?;
        }
    }
    Ok(())
}

/// One request line to one reply line (none for a notification).
pub fn handle(line: &str) -> Option<String> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return Some(error(Value::Null, -32700, &format!("parse error: {e}"))),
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
                _ => return Some(error(id, -32602, "unknown tool")),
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
        _ => error(id, -32601, "method not found"),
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
        "description": "Rate how easy a part is to mill on a 3-axis mill. Reads a STEP file, a SolidCraft design (.solidcraft, .sc, through SolidCraft headless) or a reader .json, and returns a score, a verdict, the setups and findings (what, where, why, severity, suggestions, rule id). Every finding is listed; groups names the findings of one rule with the same measured value, limit and reason (one problem in several places), each mark gives the group of its finding, and problems counts problems and places (it also leads summary when there are findings).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path of a .step, .stp, .solidcraft or .sc file (or a reader .json)" },
                "directions": { "description": "Tool directions: \"top\" (default: 3-axis, one setup, from the top only), \"6\" (3-axis, the part flipped: any of the 6 sides, several setups), \"4axis\" (4-axis indexing, rotary A around X: top, front, bottom, back and 45 degrees between; \"4axis-b\" for B around Y; a \"-reclamp\" suffix adds the two ends of the rotary axis), \"3+2\" (5-axis indexed: the 6 sides and 12 directions at 45 degrees), or a list such as [\"+z\", \"-x\"]. Simultaneous 5-axis is not rated.", "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] },
                "tool_min_radius": { "type": "number", "description": "Smallest tool radius in mm (default 3.0: a 6 mm end mill; 1/4 inch is 3.18). Molds and dies often use smaller tools: give a smaller radius for them." },
                "min_drill": { "type": "number", "minimum": 0, "description": "Smallest practical drill diameter in mm (default 3.0); a smaller hole is MACH-HOLE-SMALL. The smallest tool's diameter is the limit when it is smaller; 0 turns the check off." },
                "stock": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3, "description": "Stock size X, Y, Z in mm" },
                "travel": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3, "description": "Machine travel X, Y, Z in mm" },
                "workholding_height": { "type": "number", "description": "Height of the vise or fixture under the part in mm, for the Z room of MACH-NEAR-TRAVEL (default 100, at most a quarter of the Z travel)" },
                "tool_length": { "type": "number", "description": "Longest tool with its holder below the spindle in mm, for the Z room of MACH-NEAR-TRAVEL (default 100, at most a quarter of the Z travel)" },
                "machine": { "type": "string", "description": "The machine instead of travel: an id of list_machines (for example tormach-770mx), or words that match one machine; its X, Y, Z travel is used. A machine with specs from its operator manual (list_machines: has_specs) also gives its top spindle speed, and the travel and spindle speed findings cite the manual page" },
                "material": { "type": "string", "description": "Work material, an id of list_materials (default aluminum-6061); for example steel-1018 (cold-rolled), steel-a36 (hot-rolled), stainless-304, titanium-6al4v, acetal (Delrin), hardwood" },
                "coolant": { "type": "string", "enum": ["flood", "mist", "air", "none"], "description": "The machine's coolant (default flood; a machine whose data names its coolant fills it): flood, mist, air (air blast only) or none (dry). MACH-COOLANT is raised when the material wants more." },
                "threads": { "type": "array", "items": { "type": "string" }, "description": "Threads of the part (a STEP file has none), each SPEC:DEPTH or SPEC:DEPTH:HOLE_DEPTH in mm, for example M6x1:12:16 or 1/4-20 UNC:10" },
                "bored_holes": { "type": "array", "items": { "type": "integer", "minimum": 0 }, "description": "Wall face ids explicitly machined by boring, including standard drill diameters. Other nonstandard diameters and diameters over 32 mm are checked automatically." },
                "finish": { "description": crate::finish::mcp_description(), "oneOf": [{ "type": "string" }, { "type": "number" }] },
                "hardened": { "type": "boolean", "description": "The part is hardened (quenched) after machining (default false). For a steel, MACH-HARDEN then reports sharp inside edges (floor edges included), blind holes and thin sections beside thick ones." }
            },
            "required": ["path"]
        }
    })
}

fn render_def() -> Value {
    let mut d = tool_def();
    d["name"] = json!("render_findings");
    d["description"] = json!(
        "Picture of a part with its findings marked: an SVG (faces coloured by severity, a dot at each finding, numbered by its group in analyze_part's groups, plus one), or with format html a whole page. Same inputs as analyze_part, and view."
    );
    d["inputSchema"]["properties"]["view"] = json!({ "type": "string", "enum": ["iso", "iso-back", "top", "bottom", "front", "back", "left", "right"], "description": "Where the viewer stands (default iso)" });
    d["inputSchema"]["properties"]["format"] = json!({ "type": "string", "enum": ["svg", "html"], "description": "svg (default) or html" });
    d
}

fn machines_def() -> Value {
    json!({
        "name": "list_machines",
        "description": "The mills and routers that the machine input of analyze_part takes: id, maker, model, kind, X/Y/Z travel in mm, the units and figures the maker publishes, and the source with the date it was read. A machine with specs from its operator manual also has has_specs: true and specs: its travel and spindle speed limits, each with the manual page (CamCraftLabs#572).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Words that each must be in the maker, model or id (\"770\" lists the Tormach 770s); empty: all" }
            }
        }
    })
}

fn list_machines(args: &Value) -> Result<String, String> {
    let q = args.get("query").and_then(Value::as_str).unwrap_or("");
    let list = crate::specs::listed(&crate::machines::search(q)?)?;
    serde_json::to_string_pretty(&list).map_err(|e| format!("machines json: {e}"))
}

fn materials_def() -> Value {
    json!({
        "name": "list_materials",
        "description": "The work materials that the material input of analyze_part takes, in the order of the list: by group (Aluminium, Copper alloys, Steel, Stainless, Cast iron, Titanium and nickel alloys, Plastics, Wood and composites), each group from the easiest to the hardest to cut. Each has its id, name with shop names, group, ISO group, machinability rating in percent of B1112 steel with its source (none for plastics, wood and composites), the wall and hole limit factors, other names, a handling note where it needs one, and default (true for aluminum-6061).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Words that each must be in the name, id, group or other names (\"crs\" finds cold-rolled 1018, \"delrin\" finds acetal); empty: all" }
            }
        }
    })
}

fn list_materials(args: &Value) -> Result<String, String> {
    let q = args.get("query").and_then(Value::as_str).unwrap_or("");
    let list = crate::material_list::search(q)?;
    serde_json::to_string_pretty(&list).map_err(|e| format!("materials json: {e}"))
}

fn render_findings(args: &Value) -> Result<String, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or("path is required")?;
    let view = View::parse(args.get("view").and_then(Value::as_str).unwrap_or("iso"))?;
    let s = settings_from(args)?;
    let (b, a) = crate::analyze_with_brep(path, &s)?;
    match args.get("format").and_then(Value::as_str).unwrap_or("svg") {
        "svg" => Ok(svg(&b, &a, view)),
        "html" => Ok(html(&b, &a)),
        other => Err(format!("format '{other}': use svg or html")),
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
        _ => Err(format!("{name}: give three numbers [x, y, z]")),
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
            return Err("tool_min_radius must be above 0".into());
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
    for name in ["workholding_height", "tool_length", "min_drill"] {
        let Some(v) = args.get(name).filter(|x| !x.is_null()) else {
            continue;
        };
        let x = v.as_f64().ok_or(format!("{name}: a number in mm"))?;
        let x = crate::settings::length(name, x)?;
        match name {
            "tool_length" => s.tool_length = Some(x),
            "min_drill" => s.min_drill = x,
            _ => s.workholding_height = Some(x),
        }
    }
    let mut machine_coolant = None;
    if let Some(m) = args.get("machine").filter(|x| !x.is_null()) {
        let m = m
            .as_str()
            .ok_or("machine: give an id such as tormach-770mx")?;
        if s.travel.is_some() {
            return Err("give machine or travel, not both".into());
        }
        let m = crate::machines::lookup(m)?;
        s.travel = Some(m.travel_mm);
        machine_coolant = m.coolant;
        // A machine with specs: its manual facts, cited in the findings (CamCraftLabs#572).
        crate::specs::pick(&mut s, &m.id)?;
    }
    let given = match args.get("coolant").filter(|x| !x.is_null()) {
        Some(c) => Some(crate::coolant::parse(
            c.as_str().ok_or("coolant: give flood, mist, air or none")?,
        )?),
        None => None,
    };
    s.coolant = crate::machines::coolant_for(machine_coolant, given);
    if let Some(m) = args.get("material").and_then(Value::as_str) {
        crate::material::lookup(m)?;
        s.material = m.to_string();
    }
    if let Some(list) = args.get("threads").filter(|x| !x.is_null()) {
        let list = list.as_array().ok_or("threads: give a list of strings")?;
        for t in list {
            let t = t.as_str().ok_or("threads: each thread is a string")?;
            s.threads.push(crate::settings::parse_thread(t)?);
        }
    }
    if let Some(list) = args.get("bored_holes").filter(|v| !v.is_null()) {
        s.bored_holes = list
            .as_array()
            .ok_or("bored_holes: give a list of wall face ids")?
            .iter()
            .map(|v| {
                v.as_u64()
                    .and_then(|id| usize::try_from(id).ok())
                    .ok_or_else(|| {
                        "bored_holes: each face id must be a nonnegative integer".to_string()
                    })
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
            return Err("finish: give \"standard\", an Ra in um such as 1.6, or \"63uin\"".into());
        }
    }
    match args.get("hardened") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => s.hardened = *b,
        Some(_) => return Err("hardened: give true or false".into()),
    }
    Ok(s)
}

fn analyze_part(args: &Value) -> Result<String, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or("path is required")?;
    let s = settings_from(args)?;
    let a = crate::analyze_file(path, &s)?;
    serde_json::to_string_pretty(&a).map_err(|e| format!("result json: {e}"))
}
