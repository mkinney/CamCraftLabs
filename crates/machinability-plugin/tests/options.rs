//! The dialog's values become the CLI's settings, with the CLI's defaults and checks.

use machinability::Settings;
use machinability::settings::DEFAULT_TOOL_MIN_RADIUS;
use machinability_plugin::options::{
    AS_MACHINE, CUSTOM, FIELDS, NO_LIMIT, REOPEN, dialog_values, event_design, is_panel_event,
    rate_schema, settings, settings_to_save, verbose,
};
use serde_json::json;

#[test]
fn no_values_are_the_cli_defaults() {
    let s = settings(&json!({})).expect("settings");
    let d = Settings::default();
    assert_eq!(s.directions, d.directions);
    assert_eq!(s.tool_min_radius, d.tool_min_radius);
    assert_eq!(s.material, d.material);
    assert_eq!((s.stock, s.travel), (None, None));
}

#[test]
fn the_dialog_values_are_read() {
    let s = settings(&json!({"material": "Stainless 304", "directions": "3axis",
        "tool_min_radius": 2.5, "stock_x": 100, "stock_y": 50, "stock_z": 20,
        "travel_x": 0, "travel_y": 0, "travel_z": 0}))
    .expect("settings");
    assert_eq!(s.material, "stainless-304");
    assert_eq!(s.directions, vec![[0.0, 0.0, 1.0]]);
    assert_eq!(s.tool_min_radius, 2.5);
    assert_eq!(s.stock, Some([100.0, 50.0, 20.0]));
    assert_eq!(s.travel, None);
}

#[test]
fn bad_values_name_their_field() {
    for (v, msg) in [
        (json!({"tool_min_radius": 0}), "tool_min_radius"),
        (
            json!({"tool_min_radius": "big"}),
            "tool_min_radius: give a number",
        ),
        (json!({"travel_z": 500}), "machine travel"),
        (json!({"stock_x": -1, "stock_y": 1, "stock_z": 1}), "stock"),
        (json!({"directions": "+w"}), "directions"),
        (json!({"material": "cheese"}), "material 'cheese'"),
    ] {
        let e = settings(&v).expect_err("refused");
        assert!(e.contains(msg), "{v}: {e}");
    }
}

#[test]
fn a_panel_click_is_not_dialog_values() {
    let click = json!({"panel": "machinability", "event": "press", "path": "rate", "row": null, "value": null});
    assert!(is_panel_event(&click));
    assert!(!is_panel_event(&json!({"panel": "other"})));
    assert!(!is_panel_event(&json!({"material": "brass-360"})));
    assert_eq!(dialog_values(&click), json!({}));
    let v = dialog_values(
        &json!({"material": "brass-360", "stock_x": 0, "extra": 1, "travel_y": null}),
    );
    assert_eq!(v, json!({"material": "brass-360", "stock_x": 0}));
}

/// A call with no settings (a script's `{}`) and a panel click keep the saved settings; a
/// dialog's values replace them.
#[test]
fn only_dialog_values_are_saved() {
    assert_eq!(settings_to_save(&json!({})), None);
    assert_eq!(
        settings_to_save(&json!({"extra": 1, "material": null})),
        None
    );
    assert_eq!(
        settings_to_save(&json!({"panel": "machinability", "material": "brass-360"})),
        None
    );
    assert_eq!(
        settings_to_save(&json!({"material": "brass-360", "stock_x": 0})),
        Some(json!({"material": "brass-360", "stock_x": 0}))
    );
}

/// A `design.changed` event with no token, or a `null` one, is not a token: the plugin then asks
/// the host for the current one instead of calling every rating stale.
#[test]
fn a_null_design_is_no_token() {
    assert_eq!(event_design(&json!({})), None);
    assert_eq!(event_design(&json!({"design": null})), None);
    let t = json!({"document_id": "d", "revision": "r:1"});
    assert_eq!(event_design(&json!({ "design": t.clone() })), Some(t));
}

/// The dialog's defaults are the CLI's (CamCraftLabs#309): the top only and the shared smallest
/// tool radius, no stock and no travel limit, coolant as the machine says.
#[test]
fn the_dialog_defaults_are_the_cli_defaults() {
    let schema = rate_schema().expect("schema");
    let mut values = serde_json::Map::new();
    for (k, f) in schema["properties"].as_object().expect("properties") {
        values.insert(k.clone(), f["default"].clone());
    }
    let s = settings(&serde_json::Value::Object(values)).expect("settings");
    let d = Settings::default();
    assert_eq!(s.directions, d.directions);
    assert_eq!(s.tool_min_radius, d.tool_min_radius);
    assert_eq!(s.tool_min_radius, DEFAULT_TOOL_MIN_RADIUS);
    assert_eq!(s.material, d.material);
    assert_eq!(s.coolant, d.coolant);
    assert_eq!((s.stock, s.travel), (None, None));
    assert_eq!(
        schema["properties"]["directions"]["oneOf"][0]["const"],
        "3axis"
    );
}

/// "No limit" leaves the stock and the travel out, whatever the size fields hold.
#[test]
fn no_limit_ignores_the_size_fields() {
    let s = settings(&json!({"stock": NO_LIMIT, "stock_x": 5, "travel": NO_LIMIT, "travel_x": 5}))
        .expect("settings");
    assert_eq!((s.stock, s.travel), (None, None));
}

/// A machine of the shared list gives its travel; "Enter the travel" takes the fields.
#[test]
fn the_machine_picker_gives_the_travel() {
    let s = settings(&json!({"travel": "tormach-pcnc440"})).expect("settings");
    assert_eq!(s.travel, Some([254.0, 158.75, 254.0]));
    let s = settings(&json!({"travel": CUSTOM, "travel_x": 300, "travel_y": 200, "travel_z": 250}))
        .expect("settings");
    assert_eq!(s.travel, Some([300.0, 200.0, 250.0]));
    assert!(settings(&json!({"travel": "no-such-mill"})).is_err());
    let titles = rate_schema().expect("schema")["properties"]["travel"]["oneOf"].clone();
    assert!(titles.as_array().expect("machines").len() > 2);
}

/// The machines with specs (CamCraftLabs#572) come first in the picker, marked; picking one brings
/// its manual facts, so the rating checks its limits and cites their pages.
#[test]
fn the_picker_lists_the_machines_with_specs_first_and_picks_their_facts() {
    let schema = rate_schema().expect("schema");
    let list = schema["properties"]["travel"]["oneOf"]
        .as_array()
        .expect("machines")
        .clone();
    let first = &list[2];
    assert_eq!(first["const"], "tormach-770mx");
    let title = first["title"].as_str().expect("title");
    assert!(title.starts_with("Tormach 770MX ("), "{title}");
    assert!(
        title.ends_with(", limits from the operator manual"),
        "{title}"
    );
    let marked = list
        .iter()
        .filter(|m| {
            m["title"]
                .as_str()
                .is_some_and(|t| t.ends_with(", limits from the operator manual"))
        })
        .count();
    assert_eq!(marked, machinability::specs::all().expect("specs").len());
    assert!(
        schema["properties"]["travel"]["description"]
            .as_str()
            .is_some_and(|d| d.contains("spindle speed"))
    );

    let s = settings(&json!({"travel": "tormach-770mx"})).expect("settings");
    assert_eq!(s.machine.as_deref(), Some("tormach-770mx"));
    assert_eq!(s.travel, Some([355.6, 190.5, 336.55]));
    // a machine without specs, a typed travel and no limit keep none
    for v in [
        json!({"travel": "tormach-pcnc440"}),
        json!({"travel": CUSTOM, "travel_x": 300, "travel_y": 200, "travel_z": 250}),
        json!({"travel": NO_LIMIT}),
        json!({}),
    ] {
        assert_eq!(settings(&v).expect("settings").machine, None, "{v}");
    }
}

/// The coolant field takes the shared ids; "as the machine" is the default.
#[test]
fn the_coolant_is_read() {
    let flood = settings(&json!({})).expect("settings").coolant;
    assert_eq!(
        settings(&json!({"coolant": AS_MACHINE}))
            .expect("settings")
            .coolant,
        flood
    );
    for c in machinability::coolant::ALL {
        let s = settings(&json!({"coolant": c.id()})).expect("settings");
        assert_eq!(
            s.coolant,
            machinability::machines::coolant_for(None, Some(c))
        );
    }
    assert!(settings(&json!({"coolant": "lemonade"})).is_err());
}

/// The material list is the shared one, by name.
#[test]
fn the_materials_are_the_shared_list() {
    let schema = rate_schema().expect("schema");
    let list = schema["properties"]["material"]["oneOf"]
        .as_array()
        .expect("list")
        .clone();
    assert_eq!(
        list.len(),
        machinability::material::ids().expect("ids").len()
    );
    assert!(
        list.iter()
            .all(|m| m["title"].as_str().is_some_and(|t| !t.is_empty()))
    );
}

/// The memory line in SolidCraft's log is a debug setting, off by default (CamCraftLabs#309).
#[test]
fn the_memory_log_line_is_a_debug_setting() {
    assert!(!verbose(&json!({})));
    assert!(verbose(&json!({"verbose": true})));
    assert!(!verbose(&json!({"verbose": false})));
}

/// Every field of the dialog is in [`FIELDS`] (the values a dialog saves), but the design's
/// pass/fail requirement, which is kept in the design (CamCraftLabs#398).
#[test]
fn the_fields_are_the_dialog() {
    let schema = rate_schema().expect("schema");
    let mut keys: Vec<&str> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .map(String::as_str)
        .collect();
    let mut fields = FIELDS.to_vec();
    fields.push(machinability_plugin::requirement::KEY);
    keys.sort_unstable();
    fields.sort_unstable();
    assert_eq!(keys, fields);
}

/// **Settings** (CamCraftLabs#1505): the dialog of the entry itself, titled "Settings" and filled
/// with the saved values. The plugin marks the values it opens the dialog with; the host keeps an
/// extra property of the schema through Apply, and what is saved keeps only the dialog's fields.
#[test]
fn the_settings_dialog_marker_is_no_field_and_is_not_saved() {
    // The marker is no field of the dialog: the schema has no such property.
    let schema = rate_schema().expect("schema");
    assert!(schema["properties"].get(REOPEN).is_none());
    // A press in the ribbon or the Plugins menu comes without the marker; the plugin then opens
    // the filled dialog instead of keeping the schema's defaults (component.rs `settings`).
    let mut params = json!({"material": "steel-1018"});
    params[REOPEN] = json!(true);
    assert_eq!(dialog_values(&params), json!({"material": "steel-1018"}));
    assert_eq!(
        settings_to_save(&params),
        Some(json!({"material": "steel-1018"}))
    );
}
