//! CamCraftLabs#19 pilot: drives `camcraft-audit` through CamCraft's own
//! external-MCP client code (`camcraft_app::mcp::external_client`, NeoTech/Camcraft#3812)
//! and prints one JSON record. Provenance: our own harness over CamCraft's public crate API
//! (Apache-2.0) and the public MCP specification, revision 2025-06-18.
//!
//! This file is not built in CamCraftLabs. `pilot/camcraft-audit/run_camcraft_client.py`
//! copies it into a scratch export of a CamCraft commit as
//! `crates/app/examples/camcraft_audit_client.rs` and runs it there:
//!
//!   camcraft_audit_client <prefs.json> <server id> <calls.json>
//!
//! `prefs.json` is read the way CamCraft reads the machine's preferences
//! (`ViewPrefs::from_json`, which keeps only the entries `prefs_mcp::accept`
//! keeps). `calls.json` is a list of `{"tool": <full name>, "arguments": {..}}`.
//! The record holds the prefs notes, the listed tools under CamCraft's names,
//! the tool rows that each provider's chat request would carry, and each call's
//! answer as the client returned it. A failure is recorded, never a panic.

use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use camcraft_app::mcp::external_client::{ExternalClient, Limits, PROTOCOL, Reach};
use camcraft_app::mcp::provider::{Provider, ToolSet, tools_with_external};
use camcraft_app::prefs::ViewPrefs;
use serde_json::{Value, json};

/// A local model's turn in a chat that may change the project: the one reach
/// in which the client starts a server whose `allowCloudData` is off.
const LOCAL_TURN: Reach = Reach { cloud_model: false, offline_only: false, read_only: false };

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [prefs, id, calls] = args.as_slice() else {
        eprintln!("usage: camcraft_audit_client <prefs.json> <server id> <calls.json>");
        return ExitCode::from(2);
    };
    let record = match run(prefs, id, calls) {
        Ok(record) => record,
        Err(why) => json!({ "ok": false, "error": why }),
    };
    println!("{record}");
    if record["ok"] == json!(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn run(prefs_path: &str, id: &str, calls_path: &str) -> Result<Value, String> {
    let text = std::fs::read_to_string(prefs_path).map_err(|e| format!("prefs.json: {e}"))?;
    let (prefs, notes) = ViewPrefs::from_json(&text)?;
    let server = prefs
        .external_mcp_servers
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("CamCraft kept no external server '{id}' (notes: {notes:?})"))?;
    let calls: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string(calls_path).map_err(|e| format!("calls.json: {e}"))?,
    )
    .map_err(|e| format!("calls.json: {e}"))?;

    let cancel = AtomicBool::new(false);
    // The cloud gate first: with `allowCloudData` off, a cloud model's turn is refused
    // before any program starts.
    let cloud = Reach { cloud_model: true, ..LOCAL_TURN };
    let cloud_refusal = match ExternalClient::connect(server, &cloud, Limits::default(), &cancel) {
        Ok(_) => None,
        Err(e) => Some(e.to_string()),
    };
    let mut client =
        ExternalClient::connect(server, &LOCAL_TURN, Limits::default(), &cancel).map_err(|e| e.to_string())?;
    let listing = client.list_tools(&LOCAL_TURN, &cancel).map_err(|e| e.to_string())?;
    let tools: Vec<Value> = listing
        .tools
        .iter()
        .map(|t| {
            json!({
                "full_name": t.full_name(),
                "remote_name": t.remote_name(),
                "read_only": t.read_only(),
                "asks_first": client.asks_first(t.full_name()),
                "description": t.description(),
            })
        })
        .collect();
    let external: Vec<&str> = listing.tools.iter().map(|t| t.full_name()).collect();
    let providers: Vec<Value> = [
        ("anthropic", Provider::Anthropic),
        ("openai-chat", Provider::OpenAiChat),
        ("openai-responses", Provider::OpenAiResponses),
        ("gemini", Provider::Gemini),
    ]
    .into_iter()
    .map(|(name, provider)| {
        let rows = tools_with_external(provider, ToolSet::Full, &listing.tools);
        let carried: Vec<&str> =
            external.iter().copied().filter(|full| rows.iter().any(|row| row_names(row, full))).collect();
        json!({ "provider": name, "external_tools_carried": carried })
    })
    .collect();

    let mut answers = Vec::new();
    for call in &calls {
        let tool = call["tool"].as_str().unwrap_or_default();
        // Without the person's yes, a tool that asks first is refused by the client.
        let unasked = client.call_tool(tool, &call["arguments"], &LOCAL_TURN, false, &cancel).err().map(|e| e.to_string());
        let answer = match client.call_tool(tool, &call["arguments"], &LOCAL_TURN, true, &cancel) {
            Ok(result) => json!({ "tool": tool, "arguments": call["arguments"], "without_yes": unasked, "result": result }),
            Err(e) => json!({ "tool": tool, "arguments": call["arguments"], "without_yes": unasked, "error": e.to_string() }),
        };
        answers.push(answer);
    }
    Ok(json!({
        "ok": true,
        "protocol": PROTOCOL,
        "prefs_notes": notes,
        "cloud_turn_refused": cloud_refusal,
        "tools": tools,
        "refused_tools": listing.refused,
        "providers": providers,
        "calls": answers,
    }))
}

/// Whether one provider row names the tool `full`. Each provider puts the name
/// in its own place: `name`, `function.name` (OpenAI chat), or a row of
/// `functionDeclarations` (Gemini's one wrapping row).
fn row_names(row: &Value, full: &str) -> bool {
    row["name"] == json!(full)
        || row["function"]["name"] == json!(full)
        || row["functionDeclarations"].as_array().is_some_and(|rows| rows.iter().any(|r| row_names(r, full)))
}
