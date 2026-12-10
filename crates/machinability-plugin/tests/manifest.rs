//! The manifest, the dialog and the panel: what SolidCraft reads before it runs any plugin code.

use machinability_plugin::manifest::{COMMANDS, ID, MIN_HOST_VERSION, UPDATES_REPO, manifest};
use machinability_plugin::options::{self, PANEL};
use machinability_plugin::report::panel_declarations;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn m() -> Value {
    manifest("1.2.3").expect("manifest")
}

fn entries() -> Vec<String> {
    m()["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|e| e["name"].as_str().expect("name").to_string())
        .collect()
}

#[test]
fn the_manifest_keeps_the_release_contract() {
    // CamCraftLabs#222's packager and release workflow rely on these.
    let m = m();
    assert_eq!(m["id"], ID);
    assert_eq!(ID, "machinability");
    assert_eq!(m["version"], "1.2.3");
    assert_eq!(m["updates"]["github"], UPDATES_REPO);
    assert_eq!(m["runtime"]["module"], "machinability.wasm");
    let v: Vec<u64> = MIN_HOST_VERSION
        .split('.')
        .map(|x| x.parse().expect("number"))
        .collect();
    assert!(v.len() == 3 && v >= vec![0, 49, 0], "{MIN_HOST_VERSION}");
    assert!(m["name"].as_str().expect("name").len() <= 80);
    assert!(m["description"].as_str().expect("description").len() <= 240);
    let text = serde_json::to_string(&m).expect("json");
    assert!(
        text.len() < 128 * 1024,
        "plugin.json is {} bytes",
        text.len()
    );
}

#[test]
fn the_plugin_asks_for_little() {
    let m = m();
    let rt = &m["runtime"];
    assert_eq!(rt["commands"], json!(COMMANDS));
    assert_eq!(rt["permissions"]["command_groups"], json!(["file"]));
    assert_eq!(
        rt["permissions"]["files"],
        json!([{"name": "work", "read": true, "write": true}])
    );
    assert!(rt["permissions"].get("net").is_none());
    // At SolidCraft's default ceilings, so Install asks for nothing more.
    assert_eq!(rt["limits"]["fuel"], 100_000_000_000u64);
    assert_eq!(rt["limits"]["memory_mib"], 128);
    let caps: Vec<&str> = m["capabilities"]
        .as_array()
        .expect("caps")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for c in [
        "commands@0.2",
        "ui@0.1",
        "user-storage@0.1",
        "design@0.1",
        "forms@0.1",
    ] {
        assert!(caps.contains(&c), "{c}");
    }
    // SolidCraft 0.60.2 does not link `craft:host/limits.get` for a panel plugin: every entry
    // trapped before it ran. The world and the capabilities leave it out.
    assert!(!caps.iter().any(|c| c.starts_with("host@")), "{caps:?}");
    let wit = std::fs::read_to_string(format!("{}/wit/plugin.wit", env!("CARGO_MANIFEST_DIR")))
        .expect("wit");
    assert!(
        !wit.contains("import craft:host"),
        "the world imports craft:host"
    );
}

/// SolidCraft 0.60.2's `plugin check` refuses an entry `label` or `extensions` on a command
/// entry ("only an import or export slot claims file extensions and has a label"), and the
/// importer and exporter fields too; the effect of a command is read or edit. The names the
/// user sees come from the ribbon slot's label and the schema titles.
#[test]
fn command_entries_carry_only_command_fields() {
    let m = m();
    for e in m["runtime"]["entries"].as_array().expect("entries") {
        assert!(e.get("kind").is_none(), "{e}");
        for f in [
            "label",
            "extensions",
            "output",
            "needs_plugin_data",
            "file_first",
        ] {
            assert!(e.get(f).is_none(), "{} has `{f}`", e["name"]);
        }
        assert!(e["effect"] == "read" || e["effect"] == "edit", "{e}");
    }
    let rate = &m["runtime"]["entries"][0];
    assert_eq!(rate["name"], "rate");
    assert_eq!(
        rate["slots"],
        json!([{"kind": "ribbon", "name": "Inspect", "label": "Rate machinability"}])
    );
    assert_eq!(rate["input_schema"]["title"], "Rate machinability");
    assert_eq!(
        m["runtime"]["entries"][3]["input_schema"]["title"],
        "Is the machinability rating current?"
    );
}

#[test]
fn every_entry_has_a_test_case() {
    let dir = format!("{}/package-tests", env!("CARGO_MANIFEST_DIR"));
    let mut tested = BTreeSet::new();
    for e in std::fs::read_dir(&dir).expect("package-tests") {
        let path = e.expect("entry").path();
        let case: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
        let entry = case["entry"].as_str().expect("entry").to_string();
        assert!(entries().contains(&entry), "{}: {entry}", path.display());
        if let Some(d) = case.get("design").and_then(Value::as_str) {
            assert_eq!(
                d,
                "clean.sc",
                "{}: package.sh copies only clean.sc",
                path.display()
            );
        }
        tested.insert(entry);
    }
    for e in entries() {
        assert!(tested.contains(&e), "no case in package-tests/ for `{e}`");
    }
}

#[test]
fn the_panel_and_listener_name_real_entries() {
    let m = m();
    let rt = &m["runtime"];
    assert_eq!(rt["ui"], panel_declarations());
    let names = entries();
    let effect = |n: &str| {
        rt["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .find(|e| e["name"] == n)
            .map(|e| e["effect"].clone())
    };
    let panel = &rt["ui"]["panels"][0];
    assert_eq!(panel["id"], PANEL);
    assert_eq!(panel["zones"], json!(["right", "bottom"]));
    let nodes = panel["layout"]["nodes"].as_array().expect("nodes");
    let mut named = Vec::new();
    for n in nodes {
        let w = &n["widget"];
        for b in w["toolbar"].as_array().into_iter().flatten() {
            named.push(b["entry"].as_str().expect("entry").to_string());
        }
        if let Some(s) = w["table"]["on_select"].as_str() {
            named.push(s.to_string());
        }
        for c in w["group"].as_array().into_iter().flatten() {
            assert!(c.as_u64().is_some_and(|c| (c as usize) < nodes.len()));
        }
    }
    assert_eq!(named, ["rate", "settings", "show"]);
    assert!(named.iter().all(|n| names.contains(n)));
    let listener = &rt["listeners"][0];
    assert_eq!(listener["on"], json!(["design.changed"]));
    assert_eq!(
        effect(listener["entry"].as_str().expect("entry")),
        Some(json!("read"))
    );
    assert_eq!(effect("rate"), Some(json!("edit")));
    assert_eq!(effect("show"), Some(json!("edit")));
}

#[test]
fn the_dialog_offers_every_material_and_the_page_settings() {
    let schema = options::rate_schema().expect("schema");
    let ids = machinability::material::ids().expect("ids");
    assert_eq!(schema["properties"]["material"]["enum"], json!(ids));
    let keys: BTreeSet<&str> = schema["properties"]
        .as_object()
        .expect("props")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, options::FIELDS.into_iter().collect());
    // The headings follow the order the dialog draws the fields in: the order of the keys.
    let order: Vec<&str> = keys.into_iter().collect();
    let at = |k: &str| order.iter().position(|x| *x == k).expect("field");
    assert!(at("stock_x") < at("stock_z") && at("stock_z") < at("tool_min_radius"));
    assert!(at("tool_min_radius") < at("travel_x"));
    for (k, heading) in [
        ("stock_x", "Stock (0 = no limit)"),
        ("tool_min_radius", "Tool"),
    ] {
        assert_eq!(schema["properties"][k]["x-solidcraft-section"], heading);
    }
    assert_eq!(schema["additionalProperties"], true);
    let dirs: Vec<&str> = schema["properties"]["directions"]["oneOf"]
        .as_array()
        .expect("oneOf")
        .iter()
        .filter_map(|o| o["const"].as_str())
        .collect();
    for d in &dirs {
        machinability::settings::parse_directions(d).expect("a direction set the CLI reads");
    }
}
