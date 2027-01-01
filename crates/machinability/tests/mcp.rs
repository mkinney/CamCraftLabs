//! The MCP server: initialize, tools/list, tools/call analyze_part, errors.

mod common;

use common::data;
use machinability::mcp::{handle, serve};
use serde_json::{Value, json};

fn call(v: Value) -> Value {
    serde_json::from_str(&handle(&v.to_string()).expect("a reply")).expect("json reply")
}

#[test]
fn initialize_and_list() {
    let r = call(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}));
    assert_eq!(r["result"]["serverInfo"]["name"], "machinability");
    let r = call(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}));
    assert_eq!(r["result"]["tools"][0]["name"], "analyze_part");
    assert_eq!(r["result"]["tools"][1]["name"], "render_findings");
    assert!(
        handle(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string())
            .is_none()
    );
}

/// CamCraft's external MCP client (read at e53f0e647,
/// crates/app/src/mcp/external_client.rs) asks protocol revision 2025-06-18 and
/// closes the server when the answer differs, so the handshake is pinned here.
#[test]
fn initialize_answers_the_version_camcraft_asks() {
    let r = call(json!({"jsonrpc":"2.0","id":1,"method":"initialize",
        "params":{"protocolVersion":"2025-06-18"}}));
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
    assert!(r["result"]["capabilities"]["tools"].is_object());
}

/// A client asking a revision the server speaks gets that revision back.
#[test]
fn initialize_answers_a_supported_revision_it_is_asked_for() {
    let r = call(json!({"jsonrpc":"2.0","id":1,"method":"initialize",
        "params":{"protocolVersion":"2024-11-05"}}));
    assert_eq!(r["result"]["protocolVersion"], "2024-11-05");
}

/// Any other request gets the server's own revision, the one CamCraft accepts.
#[test]
fn initialize_answers_its_own_revision_for_any_other_request() {
    let r = call(json!({"jsonrpc":"2.0","id":1,"method":"initialize",
        "params":{"protocolVersion":"2022-11-01"}}));
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
}

#[test]
fn analyze_part_returns_findings_json() {
    let path = data("parts/sharp_corner.brep.json");
    let r = call(json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
        "params":{"name":"analyze_part","arguments":{"path": path, "directions": ["+z"], "tool_min_radius": 2.0}}}));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    let a: Value = serde_json::from_str(text).expect("analysis json");
    let findings = a["report"]["findings"].as_array().expect("findings");
    assert_eq!(findings.len(), 4);
    let f = &findings[0];
    for k in [
        "rule_id",
        "severity",
        "what",
        "location",
        "why",
        "suggestions",
    ] {
        assert!(f.get(k).is_some(), "missing {k}");
    }
    // CamCraftLabs#1644: the finding stays, and an electrode makes the corners of the blind pocket.
    let want = "costly, but possible; sinker EDM for sharp inside corners";
    assert_eq!(a["verdict"], want);
    assert_eq!(a["outlook"]["kind"], "possible");
    assert_eq!(a["outlook"]["ways"], json!(["sinker_edm"]));
}

#[test]
fn analyze_part_shows_the_small_feature_and_thin_tube_findings() {
    for (part, rule, n) in [
        ("small_features", "MACH-SMALL-FEATURE", 3),
        ("thin_tube", "MACH-THIN-CYL-WALL", 1),
        // CamCraftLabs#291: the 1/8 in round and the 7 mm round; the 45 degree chamfer is a
        // stock chamfer mill, no finding (CamCraftLabs#425)
        ("edge_round", "MACH-EDGE-ROUND", 2),
        // CamCraftLabs#425: the 20 degree chamfer; the 45 degree one is a tool line
        ("edge_chamfer", "MACH-EDGE-CHAMFER", 1),
        // CamCraftLabs#314: the bent sheet bracket and its hem
        ("sheet_bracket", "MACH-SHEET-PART", 1),
        ("sheet_bracket", "MACH-CLOSED-FOLD", 1),
    ] {
        let path = data(&format!("parts/{part}.brep.json"));
        let r = call(json!({"jsonrpc":"2.0","id":8,"method":"tools/call",
            "params":{"name":"analyze_part","arguments":{"path": path}}}));
        assert_eq!(r["result"]["isError"], false, "{r}");
        let text = r["result"]["content"][0]["text"].as_str().expect("text");
        let a: Value = serde_json::from_str(text).expect("analysis json");
        let found: Vec<&Value> = a["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .filter(|f| f["rule_id"] == rule)
            .collect();
        assert_eq!(found.len(), n, "{part}");
        assert!(found[0]["why"]["measured"].is_string());
        assert!(
            found[0]["suggestions"]
                .as_array()
                .is_some_and(|s| !s.is_empty())
        );
        // each finding marks faces for the picture
        let marked = a["marks"]
            .as_array()
            .expect("marks")
            .iter()
            .filter(|m| m["rule_id"] == rule)
            .all(|m| m["faces"].as_array().is_some_and(|f| !f.is_empty()));
        assert!(marked, "{part}");
    }
}

/// CamCraftLabs#314: through MCP, the sheet bracket's verdict says it is better made another way,
/// and the waste finding is there too.
#[test]
fn analyze_part_says_the_sheet_bracket_is_better_made_another_way() {
    let path = data("parts/sheet_bracket.brep.json");
    let r = call(json!({"jsonrpc":"2.0","id":9,"method":"tools/call",
        "params":{"name":"analyze_part","arguments":{"path": path}}}));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    let a: Value = serde_json::from_str(text).expect("analysis json");
    let verdict = a["verdict"].as_str().expect("verdict");
    assert!(
        verdict.ends_with("better made another way: cut and bent from sheet"),
        "{verdict}"
    );
    assert!(a["score"].as_f64().expect("score") <= 10.0);
    let rules: Vec<&str> = a["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(rules.contains(&"MACH-WASTE"), "{rules:?}");
}

#[test]
fn render_findings_returns_svg_and_html() {
    let path = data("parts/sharp_corner.brep.json");
    let args = |extra: Value| {
        let mut a = json!({"path": path, "directions": ["+z"]});
        for (k, v) in extra.as_object().expect("object") {
            a[k] = v.clone();
        }
        call(json!({"jsonrpc":"2.0","id":7,"method":"tools/call",
            "params":{"name":"render_findings","arguments":a}}))
    };
    let r = args(json!({"view": "top"}));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let svg = r["result"]["content"][0]["text"].as_str().expect("text");
    assert!(svg.starts_with("<svg"));
    assert_eq!(svg.matches("<circle").count(), 4, "one dot per finding");
    let r = args(json!({"format": "html"}));
    let html = r["result"]["content"][0]["text"].as_str().expect("text");
    assert!(html.contains("MACH-SHARP-CORNER") && html.contains("Content-Security-Policy"));
    assert!(!html.contains("<script"));
    assert_eq!(args(json!({"view": "sideways"}))["result"]["isError"], true);
    assert_eq!(args(json!({"format": "png"}))["result"]["isError"], true);
}

#[test]
fn errors_are_reported_not_raised() {
    let r = call(json!({"jsonrpc":"2.0","id":4,"method":"tools/call",
        "params":{"name":"analyze_part","arguments":{"path": "/nonexistent/part.json"}}}));
    assert_eq!(r["result"]["isError"], true);
    let r = call(
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"analyze_part","arguments":{}}}),
    );
    assert_eq!(r["result"]["isError"], true);
    let r = call(json!({"jsonrpc":"2.0","id":6,"method":"nope"}));
    assert_eq!(r["error"]["code"], -32601);
    let r: Value = serde_json::from_str(&handle("not json").expect("reply")).expect("json");
    assert_eq!(r["error"]["code"], -32700);
}

#[test]
fn serve_answers_each_line() {
    let input = format!(
        "{}\n\n{}\n",
        json!({"jsonrpc":"2.0","id":1,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})
    );
    let mut out = Vec::new();
    serve(input.as_bytes(), &mut out).expect("serve");
    assert_eq!(String::from_utf8(out).expect("utf8").lines().count(), 2);
}
