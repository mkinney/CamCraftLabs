//! MCP server on stdio (JSON-RPC 2.0, one message per line, no SDK): tool `check_part`.
//! Provenance: Model Context Protocol, public specification (initialize, tools/list, tools/call);
//! the same shape as machinability's server.

use crate::settings::{
    Settings, parse_point, parse_pull, parse_side_actions, parse_snap_arms, parse_texture,
};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

const PROTOCOL: &str = "2024-11-05";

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
                _ => return Some(error(id, -32602, "unknown tool")),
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

/// What `check_part` does; RULES stands for the rules of the part check.
const DESCRIPTION: &str = "Check a part for injection molding along a pull direction with a flat parting plane. Reads a STEP file, a SolidCraft design (.solidcraft, .sc, through SolidCraft headless) or a reader .json, and returns findings in the shared form (rules RULES), or for gravity casting with a process and a metal (the CAST-* part rules), the nominal wall, the marked faces, and the offered draft as a SolidCraft solid.draft script. For injection it adds hints, advice only, apart from the findings: a suggested gate (MOLD-GATE), weld lines from a fill estimate round holes, boss cores and between gates (MOLD-WELD), and the last place to fill (MOLD-VENT).";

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
        "description": DESCRIPTION.replace("RULES", &part_rules()),
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path of a .step, .stp, .solidcraft or .sc file (or a reader .json)" },
                "pull": { "description": "The direction the moving half leaves the part: \"+z\" (default), \"-x\" ..., or [x, y, z]", "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }] },
                "parting": { "type": "number", "description": "Height of the flat parting plane along the pull, in mm (default: the lowest point of the part)" },
                "process": { "type": "string", "description": "injection (default), or a gravity casting process: gravity-permanent, zamak-gravity, gravity-sand or gravity-plaster (rules CAST-*), or rotational for a hollow part in hdpe or ldpe (rules ROTO-*), or rubber for a molded rubber part (rules RUBBER-*; material rubber)" },
                "material": { "type": "string", "description": "Plastic for injection: pp (default), hdpe, ldpe, ps, abs, or the engineering resins pom (acetal), pa66, pa66-gf, pa6, pa6-gf (nylon, glass-filled), pc or tpu; the metal for a casting process (e.g. aluminium-a356, zamak-3)" },
                "hardness": { "type": "number", "description": "Hardness in Shore A, for process rubber only: outside 30-80 with an undercut gives a note (default: not given)" },
                "texture_depth": { "type": "number", "description": "Texture depth in mm on the textured faces (default: no texture)" },
                "texture_faces": { "type": "array", "items": { "type": "integer" }, "description": "The textured faces by id (default: every face)" },
                "gates": { "type": "array", "items": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }, "description": "Gate points [x, y, z] in mm on the part for the weld-line hints (default: the suggested gate)" },
                "cosmetic_faces": { "type": "array", "items": { "type": "integer" }, "description": "Show faces by id: no gate is suggested there, and a weld line on one is costly" },
                "load_faces": { "type": "array", "items": { "type": "integer" }, "description": "Hinge, snap or loaded faces by id: a weld line on one will fail" },
                "shutoff_faces": { "type": "array", "items": { "type": "integer" }, "description": "The shut-off faces of a stepped parting line by id: each is checked for its angle to the pull (MOLD-DRAFT-SHUTOFF), not for draft (default: none, a flat parting line)" },
                "glass_filled": { "type": "boolean", "description": "The plastic carries glass fibre: a thin web beside a hole (MOLD-HOLE-EDGE) is costly, not a note (default: false)" },
                "threaded_faces": { "type": "array", "items": { "type": "integer" }, "description": "Wall faces of threaded holes by id: such a hole needs a web of 3 x its diameter, not 1 x (MOLD-HOLE-EDGE)" },
                "side_actions": { "description": "Directions in which side actions (slides) leave the part, across the pull: \"+y\", \"+y;-x\" or a list such as [\"+y\", \"0,1,1\"]. An undercut that one frees is the costed MOLD-SIDE-ACTION instead of MOLD-UNDERCUT (default: none)", "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] },
                "snap_arms": { "description": "Picked snap-fit arms, each as its face ids: \"F3,F4,F5\", \"F3,F4;F9,F10\" or a list such as [\"F3,F4,F5\"]. MOLD-SNAP measures each straight arm (length, thickness, hook overlap) and gives its bending strain against the plastic's limit; MOLD-SNAP-ROOT compares its thickness with its wall and checks the radius at its root (default: none)", "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] },
                "threads": { "type": "string", "description": "Molded threads as faces and pitch in mm, such as \"F8:1.5\" or \"F3,F4:3;F9:0.5\" (rule MOLD-THREAD; default: none)" },
                "flow_leaders": { "type": "array", "items": { "type": "integer" }, "description": "Faces by id of intended flow leaders (a thicker channel from the gate): left out of the wall variation of MOLD-WALL-VAR" },
                "hinges": { "type": "array", "items": { "type": "array", "items": { "type": "integer" } }, "description": "Living hinges, one list of face ids each: the flat face of the thin web, best with the groove's walls and rounds. A marked hinge is exempt from MOLD-WALL and MOLD-THICK and is checked by MOLD-HINGE (web, land, shoulder radius, gate and weld line)" },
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
                .map(|x| {
                    x.as_f64()
                        .map(|v| v.to_string())
                        .ok_or("pull: give three numbers")
                })
                .collect::<Result<_, _>>()?;
            s.pull = parse_pull(&n.join(","))?;
        }
        Some(Value::Null) | None => {}
        Some(_) => return Err("pull: a string such as \"+z\" or three numbers".into()),
    }
    if let Some(v) = args.get("parting").filter(|v| !v.is_null()) {
        let p = v
            .as_f64()
            .filter(|p| p.is_finite())
            .ok_or("parting: a number of mm")?;
        s.parting = Some(p);
    }
    let process = args.get("process").and_then(Value::as_str);
    let material = args.get("material").and_then(Value::as_str);
    let (p, m) = crate::settings::process_and_material(process, material)?;
    s.process = p;
    s.material = m;
    if let Some(v) = args.get("texture_depth").filter(|v| !v.is_null()) {
        let d = v.as_f64().ok_or("texture_depth: a number of mm")?;
        let (d, _) = parse_texture(&d.to_string())?;
        s.texture_depth = Some(d);
    }
    if let Some(v) = args.get("hardness").filter(|v| !v.is_null()) {
        let h = v.as_f64().ok_or("hardness: a number of Shore A")?;
        s.hardness = Some(crate::rubber::valid_hardness(h)?);
    }
    s.texture_faces = face_ids(args, "texture_faces")?;
    s.cosmetic_faces = face_ids(args, "cosmetic_faces")?;
    s.load_faces = face_ids(args, "load_faces")?;
    s.shutoff_faces = face_ids(args, "shutoff_faces")?;
    s.threaded_faces = face_ids(args, "threaded_faces")?;
    if let Some(v) = args.get("glass_filled").filter(|v| !v.is_null()) {
        s.glass_filled = v.as_bool().ok_or("glass_filled: true or false")?;
    }
    if let Some(v) = args.get("hinges").filter(|v| !v.is_null()) {
        let bad = || "hinges: a list of face-id lists, one for each hinge".to_string();
        for h in v.as_array().ok_or_else(bad)? {
            let one = serde_json::json!({ "h": h });
            s.hinges.push(face_ids(&one, "h").map_err(|_| bad())?);
        }
    }
    s.flow_leaders = face_ids(args, "flow_leaders")?;
    if let Some(v) = args.get("gates").filter(|v| !v.is_null()) {
        let bad = || "gates: a list of [x, y, z] points in mm".to_string();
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
        let t = v.as_str().ok_or("threads: text such as \"F8:1.5\"")?;
        s.threads = crate::thread::parse_threads(t)?;
    }
    match args.get("side_actions") {
        Some(Value::String(t)) => s.side_actions = parse_side_actions(t)?,
        Some(Value::Array(a)) => {
            for x in a {
                let t = x
                    .as_str()
                    .ok_or("side_actions: directions as text, such as \"+y\"")?;
                s.side_actions.extend(parse_side_actions(t)?);
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => return Err("side_actions: a text such as \"+y;-x\" or a list of them".into()),
    }
    match args.get("snap_arms") {
        Some(Value::String(t)) => s.snap_arms = parse_snap_arms(t)?,
        Some(Value::Array(a)) => {
            for x in a {
                let t = x
                    .as_str()
                    .ok_or("snap_arms: face lists as text, such as \"F3,F4,F5\"")?;
                s.snap_arms.extend(parse_snap_arms(t)?);
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => {
            return Err("snap_arms: a text such as \"F3,F4;F9,F10\" or a list of them".into());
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
        .ok_or(format!("{key}: a list of face ids"))?
        .iter()
        .map(|x| {
            x.as_u64()
                .map(|n| n as usize)
                .ok_or(format!("{key}: face ids are whole numbers"))
        })
        .collect()
}

fn check_part(args: &Value) -> Result<String, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or("path is required")?;
    let s = settings_from(args)?;
    let c = crate::check_file(path, &s)?;
    serde_json::to_string_pretty(&c).map_err(|e| format!("result json: {e}"))
}
