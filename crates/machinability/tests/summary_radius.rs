//! The two items added to CamCraftLabs#261: the plain summary of a part with no findings (the
//! same text in the CLI text and markdown and the HTML page), and the default smallest tool
//! radius of 3 mm (CLI, MCP and library).

mod common;

use common::data;
use machinability::mcp::handle;
use machinability::summary::not_checked;
use machinability::{Settings, analyze_file};
use serde_json::{Value, json};

const CLEAN: &str = "parts/clean.brep.json";
/// A 3 mm wide, 20 mm deep slot with R1.45 corners (tools/step-reader/make_parts.py).
const SLOT: &str = "parts/deep_slot.brep.json";

fn cli(args: &[&str]) -> String {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(args)
        .output()
        .expect("run");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn a_part_with_no_findings_gets_a_plain_summary() {
    let a = analyze_file(&data(CLEAN), &Settings::default()).expect("analyze");
    assert!(a.report.findings.is_empty());
    let want_head = "No problems found: all faces reachable in 1 setup (top). Checked: ";
    assert!(a.summary.starts_with(want_head), "{}", a.summary);
    assert!(a.summary.ends_with(not_checked()), "{}", a.summary);
    // The checks are the rule titles of the table that ran; stock, travel and thread need a setting.
    assert!(a.checks.contains(&"sharp inside corner".to_string()));
    assert!(
        a.checks
            .contains(&"face that the tool cannot reach".to_string())
    );
    assert!(a.checks.contains(&"deep hole".to_string()));
    assert!(!a.checks.iter().any(|c| c.contains("stock")));
    for c in &a.checks {
        assert!(a.summary.contains(c.as_str()), "{c}");
    }

    let text = cli(&["analyze", &data(CLEAN)]);
    assert!(text.contains(&a.summary), "{text}");
    assert!(text.contains("docs/machinability.md#limits\n"), "{text}");
    assert!(!text.contains("No findings"), "{text}");
    let md = cli(&["analyze", &data(CLEAN), "--format", "markdown"]);
    // After the head line of CamCraftLabs#282, as in the text.
    assert!(md.starts_with("## clean.brep.json  -  score "), "{md}");
    assert!(md.contains(&format!("\n{}\n", a.summary)), "{md}");
    assert!(md.contains("docs/machinability.md#limits\n"), "{md}");
    assert!(!md.contains("No findings"), "{md}");
    let page = cli(&["render", &data(CLEAN), "--page"]);
    // The page has the one-line headline of CamCraftLabs#337 (tests/clean_page.rs).
    assert!(page.contains("<strong>No problems found.</strong>"));
    assert!(page.contains("id=\"notes\""));
    assert!(!page.contains("No findings."));

    // With a stock size the stock check runs and is named.
    let s = Settings {
        stock: Some([500.0, 500.0, 500.0]),
        ..Settings::default()
    };
    let b = analyze_file(&data(CLEAN), &s).expect("analyze");
    assert!(
        b.summary.contains("part is larger than the stock"),
        "{}",
        b.summary
    );
}

#[test]
fn a_part_with_findings_keeps_its_findings_list() {
    let a = analyze_file(&data(SLOT), &Settings::default()).expect("analyze");
    let n = a.report.findings.len();
    // The problems and their places lead the summary (CamCraftLabs#263).
    assert!(n > 0);
    assert!(
        a.summary.starts_with(&format!(
            "{}. Checked: ",
            machinability::groups::capital(&a.problems)
        )),
        "{}",
        a.summary
    );
    let text = cli(&["analyze", &data(SLOT)]);
    assert!(!text.contains("No problems found"), "{text}");
}

fn rules_of(args: &[&str]) -> String {
    cli(&[&["analyze", &data(SLOT)], args].concat())
}

#[test]
fn the_default_smallest_tool_radius_is_3_mm() {
    assert_eq!(Settings::default().tool_min_radius, 3.0);
    // The 3 mm slot fits a 2 mm tool (the old 1 mm radius) but not the default 6 mm tool.
    let default = rules_of(&[]);
    // The text report names a rule by its short id (CamCraftLabs#282).
    assert!(default.contains(" SMALL-FEATURE "), "{default}");
    assert!(default.contains("Limit: 6 mm or more"), "{default}");
    let old = rules_of(&["--tool-min-radius", "1"]);
    assert!(!old.contains(" SMALL-FEATURE "), "{old}");
    assert!(!old.contains(" SMALL-RADIUS "), "{old}");

    let call = |arguments: Value| -> Value {
        let r: Value = serde_json::from_str(
            &handle(
                &json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
                    "params":{"name":"analyze_part","arguments": arguments}})
                .to_string(),
            )
            .expect("a reply"),
        )
        .expect("json");
        serde_json::from_str(r["result"]["content"][0]["text"].as_str().expect("text"))
            .expect("json")
    };
    let has_small = |a: &Value| {
        a["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|f| f["rule_id"] == "MACH-SMALL-FEATURE")
    };
    assert!(has_small(&call(json!({"path": data(SLOT)}))));
    assert!(!has_small(&call(
        json!({"path": data(SLOT), "tool_min_radius": 1.0})
    )));
    let list =
        handle(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}).to_string()).expect("list");
    assert!(list.contains("default 3.0"), "{list}");
    assert!(list.contains("Molds and dies"), "{list}");
}
