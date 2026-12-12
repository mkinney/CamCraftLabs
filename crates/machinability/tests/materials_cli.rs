//! The material list of CamCraftLabs#289 from the CLI (`machinability materials`) and MCP
//! (`list_materials`): the same groups and order as the library, the search by shop name, and
//! a new id taken by `analyze`. Our own test.

mod common;

use common::data;
use machinability::material_list::{GROUPS, list};
use serde_json::{Value, json};
use std::process::Command;

fn cli(args: &[&str]) -> (bool, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(args)
        .output()
        .expect("run machinability");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn the_cli_lists_the_groups_in_order_and_filters_by_shop_name() {
    let (ok, out, err) = cli(&["materials"]);
    assert!(ok, "{err}");
    let heads: Vec<&str> = out.lines().filter(|l| !l.starts_with(' ')).collect();
    assert_eq!(heads, GROUPS);
    assert!(
        out.contains("aluminum-6061") && out.contains("(default)"),
        "{out}"
    );
    let (ok, out, _) = cli(&["materials", "crs"]);
    assert!(ok);
    assert_eq!(out.lines().next(), Some("Steel"), "{out}");
    assert!(
        out.contains("steel-1018") && out.contains("cold-rolled / CRS"),
        "{out}"
    );
    let (ok, out, _) = cli(&["materials", "--format", "json"]);
    assert!(ok);
    let v: Value = serde_json::from_str(&out).expect("json");
    let rows = v.as_array().expect("array");
    assert_eq!(rows.len(), list().expect("list").len());
    assert_eq!(rows[0]["id"], "aluminum-6061");
    assert_eq!(rows[0]["default"], true);
    assert_eq!(rows[0]["iso_group"], "N");
    let (ok, _, err) = cli(&["materials", "unobtainium"]);
    assert!(!ok && err.contains("no material matches"), "{err}");
    // json gives scripts an empty list instead, and --help says so
    let (ok, out, err) = cli(&["materials", "unobtainium", "--format", "json"]);
    assert!(ok, "{err}");
    assert_eq!(out.trim(), "[]");
    let (_, out, err) = cli(&["--help"]);
    assert!(
        format!("{out}{err}").contains("no match is an error in text, and [] with exit 0 in json"),
        "{out}{err}"
    );
    // the hot-rolled shop names find A36 (CamCraftLabs#289)
    let (ok, out, err) = cli(&["materials", "hot", "rolled"]);
    assert!(ok, "{err}");
    assert!(
        out.contains("steel-a36") && out.contains("Hot-rolled steel A36"),
        "{out}"
    );
    // analyze takes a new id
    let (ok, out, err) = cli(&[
        "analyze",
        &data("parts/clean.brep.json"),
        "--material",
        "plywood",
    ]);
    assert!(ok, "{err}");
    // the text report's setup line names the material id (main's textout layout)
    assert!(
        out.lines()
            .nth(1)
            .is_some_and(|l| l.contains("| plywood |")),
        "{out}"
    );
    assert!(out.contains("Plywood (Baltic birch) (plywood)"), "{out}");
}

fn mcp(req: Value) -> Value {
    let reply = machinability::mcp::handle(&req.to_string()).expect("reply");
    serde_json::from_str(&reply).expect("json")
}

#[test]
fn mcp_lists_the_same_materials_and_takes_a_new_one() {
    let r = mcp(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}));
    let tools = r["result"]["tools"].as_array().expect("tools");
    assert!(tools.iter().any(|t| t["name"] == "list_materials"));
    let r = mcp(
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_materials","arguments":{}}}),
    );
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    let rows: Vec<Value> = serde_json::from_str(text).expect("rows");
    let ids: Vec<&str> = rows.iter().filter_map(|v| v["id"].as_str()).collect();
    let want: Vec<String> = list().expect("list").into_iter().map(|e| e.id).collect();
    assert_eq!(ids, want);
    let r = mcp(
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_materials","arguments":{"query":"delrin"}}}),
    );
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    let rows: Vec<Value> = serde_json::from_str(text).expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], "acetal");
    assert_eq!(rows[0]["group"], "Plastics");
    let s = machinability::mcp::settings_from(&json!({"material": "carbon-fibre"})).expect("s");
    assert_eq!(s.material, "carbon-fibre");
}

#[test]
fn the_mcp_material_examples_are_ids_of_the_list() {
    // every example id must be a material of the list (steel-a36 is offered since it has a source)
    let r = mcp(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}));
    let tools = r["result"]["tools"].as_array().expect("tools");
    let ids: Vec<String> = list().expect("list").into_iter().map(|e| e.id).collect();
    let analyze = tools
        .iter()
        .find(|t| t["name"] == "analyze_part")
        .expect("analyze_part");
    let d = analyze["inputSchema"]["properties"]["material"]["description"]
        .as_str()
        .expect("description");
    assert!(d.contains("steel-a36 (hot-rolled)"), "{d}");
    for t in tools {
        let Some(d) = t["inputSchema"]["properties"]["material"]["description"].as_str() else {
            continue;
        };
        let (_, examples) = d.split_once("for example").expect("examples");
        let named: Vec<&str> = examples
            .split(',')
            .filter_map(|e| e.split_whitespace().next())
            .collect();
        assert!(named.len() >= 4, "{d}");
        for id in named {
            assert!(
                ids.iter().any(|i| i == id),
                "{}: {id} is not a material",
                t["name"]
            );
        }
    }
}
