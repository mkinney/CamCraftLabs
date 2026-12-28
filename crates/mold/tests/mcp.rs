//! The MCP server: handshake, the tool list, a check through `check_part`, and errors.

mod common;

use common::data;
use mold::mcp::{handle, serve, settings_from};
use serde_json::{Value, json};

fn call(req: Value) -> Value {
    serde_json::from_str(&handle(&req.to_string()).expect("a reply")).expect("json")
}

fn tool(args: Value) -> Value {
    call(json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": "check_part", "arguments": args } }))
}

#[test]
fn initialize_and_list_name_the_tool() {
    let r = call(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }));
    assert_eq!(r["result"]["serverInfo"]["name"], "mold");
    let l = call(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
    assert_eq!(l["result"]["tools"][0]["name"], "check_part");
    assert_eq!(
        l["result"]["tools"][0]["inputSchema"]["required"],
        json!(["path"])
    );
    // a notification gets no reply
    assert!(handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
}

#[test]
fn check_part_returns_findings_in_the_shared_form() {
    let path = data("parts/strip.brep.json");
    let r = tool(json!({ "path": path, "pull": [0, 0, 1], "material": "PP" }));
    assert_eq!(r["result"]["isError"], false);
    let c: Value = serde_json::from_str(r["result"]["content"][0]["text"].as_str().expect("text"))
        .expect("check");
    let ids: Vec<&str> = c["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|f| f["rule_id"].as_str().expect("id"))
        .collect();
    assert!(ids.contains(&"MOLD-STRIP"), "{ids:?}");
    assert!(
        c["report"]["findings"]
            .as_array()
            .expect("f")
            .iter()
            .all(|f| f["tool"] == "mold")
    );
    assert_eq!(c["material"], "pp");
}

/// CamCraftLabs#1406: MoldCraft can use the core lift and the steam places through check-part.
#[test]
fn a_sand_casting_asks_for_its_core_lift_and_its_vents() {
    // The open box along +X has a core the metal lifts (the cast-core-sand case of expected.json).
    let r = tool(
        json!({ "path": data("parts/draft.brep.json"), "pull": [1, 0, 0],
        "process": "gravity-sand", "material": "aluminium-a356" }),
    );
    assert_eq!(r["result"]["isError"], false, "{r}");
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    assert!(text.contains("CAST-CORE-FLOAT"), "{text}");
    // The boss and the wall 1.5 mm apart trap steam in the thin sand that formed the gap.
    let r = tool(json!({ "path": data("test-parts/boss_wall_near.brep.json"),
        "process": "gravity-sand", "material": "aluminium-a356" }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    assert!(text.contains("CAST-THIN-SAND"), "{text}");
}

#[test]
fn bad_calls_are_errors() {
    assert_eq!(tool(json!({}))["result"]["isError"], true);
    assert_eq!(
        tool(json!({ "path": "/no/such/part.step" }))["result"]["isError"],
        true
    );
    let unknown = call(
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "nope" } }),
    );
    assert_eq!(unknown["error"]["code"], -32602);
    let method = call(json!({ "jsonrpc": "2.0", "id": 4, "method": "nope" }));
    assert_eq!(method["error"]["code"], -32601);
    let parse: Value = serde_json::from_str(&handle("{").expect("reply")).expect("json");
    assert_eq!(parse["error"]["code"], -32700);
}

#[test]
fn settings_are_read_and_checked() {
    let s = settings_from(&json!({ "pull": "-y", "parting": 4.5, "material": "abs",
        "texture_depth": 0.05, "texture_faces": [1, 3] }))
    .expect("settings");
    assert_eq!(s.pull, [0.0, -1.0, 0.0]);
    assert_eq!(s.parting, Some(4.5));
    assert_eq!(s.material, "abs");
    assert_eq!(s.texture_depth, Some(0.05));
    assert_eq!(s.texture_faces, vec![1, 3]);
    for bad in [
        json!({ "pull": 3 }),
        json!({ "pull": [0, "a", 1] }),
        json!({ "parting": "low" }),
        json!({ "material": "wood" }),
        json!({ "texture_depth": -1 }),
        json!({ "texture_faces": [1.5] }),
        json!({ "process": "die-casting" }),
        json!({ "process": "gravity-permanent" }),
        json!({ "process": "zamak-gravity", "material": "aluminium-a356" }),
    ] {
        assert!(settings_from(&bad).is_err(), "{bad}");
    }
    // A gravity casting process with its metal (CamCraftLabs#235).
    let s = settings_from(&json!({ "process": "Zamak-Gravity", "material": "ZA-8" }))
        .expect("casting settings");
    assert_eq!(
        (s.process.as_str(), s.material.as_str()),
        ("zamak-gravity", "za-8")
    );
    let r = tool(json!({ "path": data("parts/thick.brep.json"),
        "process": "gravity-permanent", "material": "aluminium-a356" }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    assert!(
        text.contains("CAST-RISER") && text.contains("CAST-DRY"),
        "{text}"
    );
}

#[test]
fn serve_answers_line_by_line() {
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n{\"jsonrpc\":\"2.0\",\"method\":\"x\"}\n";
    let mut out = Vec::new();
    serve(input.as_bytes(), &mut out).expect("serve");
    let text = String::from_utf8(out).expect("utf8");
    assert_eq!(text.lines().count(), 1);
    assert!(text.contains("\"id\":1"));
}
