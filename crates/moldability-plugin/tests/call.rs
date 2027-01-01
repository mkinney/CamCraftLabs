//! The call of a program keeps nothing, and the dialog of the user is known by its fields
//! (CamCraftLabs#1631). The runs themselves are in ci/at_once_check.py.

use moldability_plugin::call::{DIALOG, of_a_program};
use moldability_plugin::options::check_schema;
use plugin_panel::call::always_sent;
use serde_json::{Value, json};

/// The values that SolidCraft's dialog of `check` sends when the user changes nothing.
fn untouched() -> Value {
    let s = check_schema().expect("schema");
    let sent = always_sent(&s).into_iter();
    sent.map(|k| (k.to_string(), s["properties"][k]["default"].clone()))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// A field added to the dialog must be added to [`DIALOG`] too, else nothing tells its user from a program.
#[test]
fn the_dialog_is_that_of_the_manifest() {
    let s = check_schema().expect("schema");
    let (mut want, mut have) = (always_sent(&s), DIALOG.to_vec());
    want.sort_unstable();
    have.sort_unstable();
    assert_eq!(have, want);
}

#[test]
fn the_user_is_no_program() {
    let mut filled = untouched();
    assert!(!of_a_program("check", &filled));
    filled["side_actions"] = json!("+x");
    assert!(!of_a_program("check", &filled));
    let press = json!({"panel": "moldability", "event": "press"});
    for entry in ["check", "export-report", "fix-draft", "make-mold", "show"] {
        assert!(!of_a_program(entry, &press), "{entry}");
    }
    for entry in ["export-report", "settings", "changed", "leave", "step-next"] {
        assert!(!of_a_program(entry, &json!({})), "{entry}");
    }
}

#[test]
fn the_calls_of_scripts_and_agents_keep_nothing() {
    for (entry, params) in [
        ("check", json!({})),
        ("check", json!({"process": "gravity-sand"})),
        ("export-report", json!({"material": "ps"})),
        ("fix-draft", json!({})),
        ("fix-corners", json!({"finding": 2})),
        ("make-mold", json!({"machine": "pim-150a"})),
    ] {
        assert!(of_a_program(entry, &params), "{entry} {params}");
    }
}
