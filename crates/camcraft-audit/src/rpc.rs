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
pub fn serve(server: &Server, input: impl BufRead, out: impl Write) -> std::io::Result<()> {
    serve_with_limit(server, input, out, MAX_LINE)
}

/// One line as read by `read_line`.
enum Line {
    /// A whole line (at most `max` bytes, plus its newline).
    Text(Vec<u8>),
    /// A line longer than `max`: its rest was dropped without being stored.
    TooLong,
    /// The end of input.
    Eof,
}

/// One line, read with at most `max + 1` bytes in memory.
fn read_line(input: &mut impl BufRead, max: usize) -> std::io::Result<Line> {
    let mut buf = Vec::new();
    let mut limited = std::io::Read::take(&mut *input, max as u64 + 1);
    let n = limited.read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(Line::Eof);
    }
    if buf.ends_with(b"\n") || buf.len() <= max {
        return Ok(Line::Text(buf));
    }
    // Too long: skip up to the next newline.
    loop {
        let (skip, found) = {
            let chunk = input.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            match chunk.iter().position(|&b| b == b'\n') {
                Some(i) => (i + 1, true),
                None => (chunk.len(), false),
            }
        };
        input.consume(skip);
        if found {
            break;
        }
    }
    Ok(Line::TooLong)
}

/// `serve` with the longest line as a parameter (tests use a small one).
pub fn serve_with_limit(
    server: &Server,
    mut input: impl BufRead,
    mut out: impl Write,
    max: usize,
) -> std::io::Result<()> {
    loop {
        let reply = match read_line(&mut input, max)? {
            Line::Eof => break,
            Line::TooLong => Some(error(&Value::Null, -32600, "request line too long")),
            Line::Text(bytes) => {
                let line = String::from_utf8_lossy(&bytes);
                if line.trim().is_empty() {
                    continue;
                }
                match serde_json::from_str::<Value>(&line) {
                    Ok(msg) => handle(server, &msg),
                    Err(e) => Some(error(&Value::Null, -32700, &format!("parse error: {e}"))),
                }
            }
        };
        if let Some(r) = reply {
            writeln!(out, "{r}")?;
            out.flush()?;
        }
    }
    Ok(())
}
