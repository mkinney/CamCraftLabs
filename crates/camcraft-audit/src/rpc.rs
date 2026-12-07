//! JSON-RPC 2.0 over newline-delimited stdio, the part of MCP 2025-06-18
//! that a tools-only server needs: `initialize`, `notifications/initialized`,
//! `ping`, `tools/list`, `tools/call`. Provenance: the public MCP specification.

use std::io::{BufRead, Write};

use serde_json::{Value, json};

use crate::tools::Server;

/// The one protocol revision this server speaks (CamCraft's client sends the same).
pub const PROTOCOL: &str = "2025-06-18";
/// The longest request line that is read. A bigger one is answered with an error.
pub const MAX_LINE: usize = 16 * 1024 * 1024;

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// The answer to one parsed message, or `None` for a notification.
pub fn handle(server: &Server, msg: &Value) -> Option<Value> {
    let id = msg.get("id")?; // no id: a notification, never answered
    let params = &msg["params"];
    let ok = |result: Value| json!({ "jsonrpc": "2.0", "id": id, "result": result });
    Some(match msg["method"].as_str() {
        Some("initialize") => ok(json!({
            // The client's revision is not echoed: the server names the one it speaks,
            // and the client decides (MCP lifecycle).
            "protocolVersion": PROTOCOL,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "camcraft-audit", "version": env!("CARGO_PKG_VERSION") }
        })),
        Some("ping") => ok(json!({})),
        Some("tools/list") => ok(json!({ "tools": server.list() })),
        Some("tools/call") => match params["name"].as_str() {
            None => error(id, -32602, "tools/call needs a tool name"),
            Some(name) => match server.call(name, params.get("arguments").unwrap_or(&json!({}))) {
                Ok(result) => ok(result),
                Err(e) => error(id, -32602, &e.0),
            },
        },
        Some(m) => error(id, -32601, &format!("method not found: {m}")),
        None => error(id, -32600, "invalid request"),
    })
}

/// Reads lines until the input ends. A line that is not JSON gets a `-32700`.
pub fn serve(server: &Server, input: impl BufRead, mut out: impl Write) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        // `lines()` has already buffered the whole line, so this answers an
        // oversize line but does not bound memory (see the decision file).
        let reply = if line.len() > MAX_LINE {
            Some(error(&Value::Null, -32600, "request line too long"))
        } else {
            match serde_json::from_str::<Value>(&line) {
                Ok(msg) => handle(server, &msg),
                Err(e) => Some(error(&Value::Null, -32700, &format!("parse error: {e}"))),
            }
        };
        if let Some(r) = reply {
            writeln!(out, "{r}")?;
            out.flush()?;
        }
    }
    Ok(())
}
