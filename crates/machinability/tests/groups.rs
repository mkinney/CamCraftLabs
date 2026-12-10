//! Repeated findings as one problem (CamCraftLabs#263) in every output: the CLI text and
//! Markdown, the MCP answer, the HTML page and the SVG picture, on the slot plate test part, with
//! the six sides of `expected.json` (the default is top only since CamCraftLabs#261; from the top
//! the thin wall is not found, and the plate is "1 problem in 72 places").

mod common;

use common::{data, six_sides};
use machinability::{analyze_with_brep, page, render};
use serde_json::{Value, json};

fn cli(format: &str) -> String {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args([
            "analyze",
            &data("parts/slot_plate.brep.json"),
            "--directions",
            "6",
            "--format",
            format,
        ])
        .output()
        .expect("run the CLI");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf8")
}

#[test]
fn cli_text_shows_one_problem_with_its_72_places() {
    let t = cli("text");
    let head = t.lines().next().expect("head line");
    assert!(head.ends_with("; 2 problems in 73 places"), "{head}");
    assert_eq!(
        t.matches("[MACH-SHARP-CORNER]").count(),
        1,
        "one card for the corners"
    );
    assert!(t.contains("[MACH-SHARP-CORNER] Sharp inside corner: 72 places\n"));
    assert_eq!(
        t.matches("    why: ").count(),
        2,
        "the reason once for each problem"
    );
    assert_eq!(t.matches("    suggestion 1: ").count(), 2);
    assert!(t.contains("    places (72):\n      1. edge between face "));
    assert!(t.contains("\n      72. edge between face "));
    assert_eq!(t.matches("[MACH-THIN-WALL]").count(), 1);
}

#[test]
fn cli_markdown_shows_one_problem_with_collapsed_places() {
    let m = cli("markdown");
    assert!(m.starts_with("2 problems in 73 places.\n\n"), "{m}");
    assert_eq!(m.matches("`MACH-SHARP-CORNER`").count(), 1);
    assert!(m.contains("<details><summary>72 places</summary>"));
    // The places are a list inside the corner card (CamCraftLabs#269), and only there.
    assert_eq!(m.matches("\n    - edge between face ").count(), 72);
    assert!(m.contains("- **Sharp inside corner**: 72 places _("), "{m}");
}

#[test]
fn cli_json_keeps_every_place_with_its_group() {
    let a: Value = serde_json::from_str(&cli("json")).expect("json");
    assert_eq!(a["report"]["findings"].as_array().map(Vec::len), Some(73));
    assert_eq!(a["problems"], "2 problems in 73 places");
    assert!(
        a["summary"]
            .as_str()
            .is_some_and(|s| s.starts_with("2 problems in 73 places. Checked: "))
    );
    assert_eq!(a["groups"][0]["rule_id"], "MACH-SHARP-CORNER");
    assert_eq!(
        a["groups"][0]["findings"].as_array().map(Vec::len),
        Some(72)
    );
    let marks = a["marks"].as_array().expect("marks");
    assert!(marks.iter().all(|m| m["group"].is_u64()));
}

#[test]
fn mcp_answer_has_the_groups() {
    let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"analyze_part","arguments":{"path": data("parts/slot_plate.brep.json"), "directions": "6"}}});
    let r: Value =
        serde_json::from_str(&machinability::mcp::handle(&req.to_string()).expect("reply"))
            .expect("json");
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    let a: Value = serde_json::from_str(text).expect("analysis");
    assert_eq!(a["groups"][0]["count"], 72);
    assert_eq!(a["groups"][1]["rule_id"], "MACH-THIN-WALL");
    assert_eq!(a["report"]["findings"].as_array().map(Vec::len), Some(73));
    assert_eq!(a["marks"][72]["group"], 1);
}

#[test]
fn page_and_picture_number_each_problem_once() {
    let (b, a) =
        analyze_with_brep(&data("parts/slot_plate.brep.json"), &six_sides()).expect("analyze");
    let html = page::html(&b, &a);
    assert!(
        html.contains("<h2>Findings: 2 problems in 73 places</h2>"),
        "summary line"
    );
    assert_eq!(
        html.matches("<li class=\"f\"").count(),
        2,
        "one card for each problem"
    );
    assert!(html.contains("<details><summary>72 places</summary>"));
    assert_eq!(html.matches("<li class=\"p\">").count(), 72);
    assert!(html.contains("<th>Problems</th><th>Places</th>"));
    let svg = render::svg(&b, &a, render::View::Top);
    // every corner dot carries the number of its card
    assert_eq!(svg.matches("<title>1 MACH-SHARP-CORNER").count(), 72);
    assert_eq!(svg.matches("<title>2 MACH-THIN-WALL").count(), 1);
}
