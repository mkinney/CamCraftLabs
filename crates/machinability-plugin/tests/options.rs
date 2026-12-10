//! The dialog's values become the CLI's settings, with the CLI's defaults and checks.

use machinability::Settings;
use machinability_plugin::options::{
    dialog_values, event_design, is_panel_event, settings, settings_to_save,
};
use machinability_plugin::report::{Cell, status};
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

#[test]
fn the_status_cell_is_the_summary_status_row() {
    assert_eq!(
        status("old"),
        vec![("/summary/4/value".to_string(), Cell::Text("old".into()))]
    );
}
