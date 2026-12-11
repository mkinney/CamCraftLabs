//! The manifest, the dialog and the panel: what SolidCraft reads before it runs any plugin code.

use machinability_plugin::manifest::{COMMANDS, ID, MIN_HOST_VERSION, UPDATES_REPO, manifest};
use machinability_plugin::options::{self, PANEL};
use machinability_plugin::report::panel_declarations;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn m() -> Value {
    manifest("1.2.3").expect("manifest")
}

/// The designs package.sh copies into the package's tests/ folder.
const PACKAGED: [&str; 5] = [
    "clean.sc",
    "sharp_corner.sc",
    "slot_plate.sc",
    "deep_hole.sc",
    "deep_slot.sc",
];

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
        json!([{"name": "work-folder-for-step-export", "read": true, "write": true}])
    );
    assert_eq!(
        machinability_plugin::WORK_GRANT,
        "work-folder-for-step-export"
    );
    assert!(rt["permissions"].get("net").is_none());
    // Fuel at SolidCraft's default ceiling, so Install asks for no more fuel.
    assert_eq!(rt["limits"]["fuel"], 100_000_000_000u64);
    // Memory above the default 128 MiB that the demo part crossed (CamCraftLabs#315); Install
    // asks the user to approve it. SolidCraft takes 1 to 4096 MiB.
    let mib = rt["limits"]["memory_mib"].as_u64().expect("memory_mib");
    assert_eq!(mib, machinability_plugin::manifest::MEMORY_MIB);
    assert!(mib > 128 && mib <= 4096, "{mib}");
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

/// SolidCraft 0.60.2's `plugin check` takes 1 to 32 entries, each named with 1 to 64 lowercase
/// letters, digits and dashes, not starting or ending with a dash (its error message).
#[test]
fn entry_names_are_what_plugin_check_accepts() {
    let names = entries();
    assert!((1..=32).contains(&names.len()), "{names:?}");
    for n in &names {
        let ok = (1..=64).contains(&n.len())
            && n.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !n.starts_with('-')
            && !n.ends_with('-');
        assert!(ok, "entry name `{n}`");
    }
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
        json!([{"kind": "ribbon", "name": "Inspect", "label": "Rate this design"}])
    );
    assert_eq!(rate["input_schema"]["title"], "Rate this design");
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
        // A case that gives its own grants grants the memory request as Install does
        // (CamCraftLabs#315); without it SolidCraft stops the run at its 128 MiB ceiling.
        if let Some(g) = case.get("grants") {
            assert_eq!(
                g["memory_mib"],
                machinability_plugin::manifest::MEMORY_MIB,
                "{}",
                path.display()
            );
        }
        assert!(entries().contains(&entry), "{}: {entry}", path.display());
        if let Some(d) = case.get("design").and_then(Value::as_str) {
            // `part-<name>.sc` is made in CI from tools/solidcraft-parts/<name>.json before
            // `plugin test` runs (`plugin_ci.py memory`: the demo part of CamCraftLabs#267).
            let design = match d.strip_prefix("part-").and_then(|x| x.strip_suffix(".sc")) {
                Some(name) => {
                    assert_eq!(name, "machinability_demo", "{}", path.display());
                    format!(
                        "{}/../../tools/solidcraft-parts/{name}.json",
                        env!("CARGO_MANIFEST_DIR")
                    )
                }
                None => {
                    assert!(
                        PACKAGED.contains(&d),
                        "{}: package.sh copies only {PACKAGED:?}",
                        path.display()
                    );
                    format!(
                        "{}/../../tools/solidcraft-parts/designs/{d}",
                        env!("CARGO_MANIFEST_DIR")
                    )
                }
            };
            assert!(std::path::Path::new(&design).is_file(), "{design}");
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
    assert_eq!(
        named,
        [
            "rate",
            "settings",
            "show",
            "fix-row",
            "fix-like",
            "fix-all",
            "fix-drill-point",
            "fix-through",
            "fix-shorten",
            "fix-smaller-drill",
            "fix-larger-drill",
            "fix-grow-radius"
        ]
    );
    assert!(named.iter().all(|n| names.contains(n)));
    // Apply fix (CamCraftLabs#264, #312) changes the design, so its entries are edits (one
    // undo step each).
    for e in [
        "fix",
        "fix-row",
        "fix-like",
        "fix-all",
        "fix-finding",
        "fix-drill-point",
        "fix-through",
        "fix-shorten",
        "fix-smaller-drill",
        "fix-larger-drill",
        "fix-grow-radius",
    ] {
        assert_eq!(effect(e), Some(json!("edit")), "{e}");
    }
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
fn the_fix_dialog_defaults_to_every_corner_with_the_rule_radius() {
    let m = m();
    let fix = m["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|e| e["name"] == "fix")
        .expect("fix entry")
        .clone();
    assert_eq!(fix["job"], true);
    assert_eq!(
        fix["slots"],
        json!([{"kind": "ribbon", "name": "Inspect", "label": "Fix sharp corners"}])
    );
    assert_eq!(fix["input_schema"]["title"], "Fix sharp corners");
    let p = &fix["input_schema"]["properties"];
    for k in ["finding", "like", "radius"] {
        assert_eq!(p[k]["default"], 0, "{k}");
    }
    assert_eq!(p["radius"]["maximum"], 100);
    // The dialog's defaults are the same pick and radius as no parameters at all.
    let defaults = json!({"finding": 0, "like": 0, "radius": 0});
    let s = machinability::Settings::default();
    assert_eq!(
        machinability_plugin::fix::pick(&defaults).expect("pick"),
        machinability::fix::Pick::All
    );
    assert_eq!(
        machinability_plugin::fix::radius(&defaults, &s).expect("radius"),
        machinability::fix::default_radius(&s)
    );
    // The only command that changes the design.
    assert!(COMMANDS.contains(&"solid.fillet"));
}

#[test]
fn a_fix_uses_the_saved_settings_with_the_given_fields_on_top() {
    let saved = json!({"material": "steel-1018", "tool_min_radius": 2.0});
    let merged = options::merged(&saved, &json!({"tool_min_radius": 3.0, "finding": 2}));
    assert_eq!(
        merged,
        json!({"material": "steel-1018", "tool_min_radius": 3.0})
    );
    assert_eq!(options::merged(&saved, &json!({})), saved);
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
