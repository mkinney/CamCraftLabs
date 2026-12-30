//! What a press in the ribbon does (CamCraftLabs#1498): a refusal of **Show jaws** reaches the panel
//! with its reason, **Confirm threads** runs at once.
//! Provenance: our own tests; what a dialog sends is SolidCraft's `plugin_menu.rs` (Apache-2.0),
//! v0.75.0: a choice is always sent, an optional text that is empty is left out.

use machinability_plugin::jaws;
use machinability_plugin::manifest::manifest;
use machinability_plugin::options::{from_ribbon, is_panel_event};
use machinability_plugin::tapped;
use serde_json::{Value, json};

fn entry(name: &str) -> Value {
    let m = manifest("1.2.3").expect("manifest");
    let all = m["runtime"]["entries"].as_array().expect("entries").clone();
    all.into_iter().find(|e| e["name"] == name).expect(name)
}

/// A refusal is told in the panel only for a panel event (component.rs `shown`).
#[test]
fn the_dialog_of_show_jaws_tells_the_panel_why_it_refused() {
    for sent in [
        json!({"setup": "", "jaws": "v"}),
        json!({"jaws": "v"}),
        json!({"setup": "top", "jaws": ""}),
        json!({}),
    ] {
        let got = from_ribbon(jaws::ENTRY, sent.clone());
        assert!(is_panel_event(&got), "{sent}");
        // What the dialog asked for is still asked for.
        for (key, value) in sent.as_object().expect("object") {
            assert_eq!(&got[key], value, "{sent}");
        }
    }
    // The dialog of the settings is no press in the panel: its values count.
    let rate = json!({"material": "aluminum-6061"});
    assert_eq!(from_ribbon("rate", rate.clone()), rate);
}

/// The panel names the threads that a press confirmed: the holes themselves look as before.
#[test]
fn confirm_threads_says_what_it_did() {
    let now = ["M5 x 0.8".to_string(), "M6 x 1".to_string()];
    let said = tapped::checked(&now).expect("a status");
    assert_eq!(
        said,
        "Checked as threads now: M5 x 0.8, M6 x 1. Undo to go back."
    );
    assert_eq!(tapped::checked(&[]), None);
}

/// SolidCraft leaves the dialog out only for an entry without fields.
#[test]
fn confirm_threads_runs_at_once() {
    let schema = &entry(tapped::ENTRY)["input_schema"];
    assert_eq!(schema["x-solidcraft-dialog"], false);
    assert_eq!(schema["properties"], json!({}));
    // A script still names threads, and reads here how.
    assert_eq!(schema["additionalProperties"], true);
    for field in ["thread", "remove"] {
        let of = &schema["patternProperties"][format!("^{field}$")];
        assert_eq!(of["type"], "string", "{field}");
        assert!(of["description"].is_string(), "{field}");
    }
}

/// SolidCraft opens an entry's own form with the defaults, and Apply then saves those (CamCraftLabs#1546). So
/// **Check part** in the ribbon runs `settings`, which has no form of its own: it opens that of the check with
/// what is saved. The check itself is left out of the menus, because only the panel names it.
#[test]
fn the_ribbon_opens_the_form_with_the_saved_settings() {
    assert!(entry("rate").get("slots").is_none());
    let settings = entry("settings");
    assert_eq!(
        settings["slots"],
        json!([{"kind": "ribbon", "name": "Inspect", "label": "Check part"}])
    );
    assert_eq!(settings["input_schema"]["x-solidcraft-dialog"], false);
    assert_eq!(settings["input_schema"]["properties"], json!({}));
    // The form writes the design's requirement (CamCraftLabs#398), which SolidCraft refuses to an entry
    // that only reads; so it runs `rate`, and its title says what it is (CamCraftLabs#1505).
    assert_eq!(entry("rate")["effect"], "edit");
    assert_eq!(entry("rate")["input_schema"]["title"], "Settings");
    let ui = manifest("1.2.3").expect("manifest")["runtime"]["ui"].to_string();
    assert!(ui.contains("\"entry\":\"rate\""), "{ui}");
    let glue = include_str!("../src/component/requirement.rs");
    assert!(glue.contains("stored(\"settings\")"));
    assert!(glue.contains("forms::open(\"rate\", &values"));
}
