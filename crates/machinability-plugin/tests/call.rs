//! The call of a program keeps nothing, and the dialog of the user is known by its fields
//! (CamCraftLabs#1631, #1632). The runs themselves are in ci/at_once.py.

use machinability::rotate::names;
use machinability_plugin::call::{DIALOGS, of_a_program, settings, with_settings};
use machinability_plugin::intent;
use machinability_plugin::manifest::manifest;
use plugin_panel::call::{always_sent, is_dialog};
use serde_json::{Value, json};

fn schema(entry: &str) -> Value {
    let m = manifest("1.2.3").expect("manifest");
    let commands = m["runtime"]["entries"].as_array();
    commands
        .expect("entries")
        .iter()
        .find(|e| e["name"] == entry)
        .unwrap_or_else(|| panic!("no {entry}"))["input_schema"]
        .clone()
}

/// The values that SolidCraft's dialog of `entry` sends when the user changes nothing.
fn untouched(entry: &str) -> Value {
    let s = schema(entry);
    let sent = always_sent(&s).into_iter();
    sent.map(|k| (k.to_string(), s["properties"][k]["default"].clone()))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// A field added to a dialog must be added to [`DIALOGS`] too, else nothing tells its user from a program.
#[test]
fn the_dialogs_are_those_of_the_manifest() {
    for (entry, fields) in DIALOGS {
        let s = schema(entry);
        let (mut want, mut have) = (always_sent(&s), fields.to_vec());
        want.sort_unstable();
        have.sort_unstable();
        assert_eq!(have, want, "{entry}");
    }
}

#[test]
fn the_dialog_of_the_user_is_no_call_of_a_program() {
    for (entry, _) in DIALOGS {
        assert!(!of_a_program(entry, &untouched(entry)), "{entry}");
    }
    let mut filled = untouched("rate");
    filled["requirement"] = json!("score>=70");
    filled["own"] = json!("lathe");
    assert!(!of_a_program("rate", &filled));
}

#[test]
fn a_press_in_the_panel_or_the_ribbon_is_no_call_of_a_program() {
    let press = json!({"panel": "machinability", "event": "press"});
    for entry in [
        "rate",
        "fix",
        "fix-row",
        "make-it",
        "tap-confirm",
        "report-save",
        "show",
    ] {
        assert!(!of_a_program(entry, &press), "{entry}");
    }
    for entry in [
        "tap-confirm",
        "report-save",
        "settings",
        "log-save",
        "changed",
    ] {
        assert!(!of_a_program(entry, &json!({})), "{entry}");
    }
}

/// The calls of the issue, and those of the guide ("Agents and scripts").
#[test]
fn the_calls_of_scripts_and_agents_keep_nothing() {
    for (entry, params) in [
        ("rate", json!({})),
        ("rate", json!({"directions": "6", "tool_min_radius": 1})),
        ("rate", json!({"requirement": "score>=70"})),
        ("fix", json!({"finding": 3})),
        ("fix-finding", json!({"action": "shorten", "finding": 5})),
        ("make-it", json!({})),
        ("set-intent", json!({"material": "aluminum-6061"})),
        ("show-jaws", json!({"setup": "right"})),
        ("tap-confirm", json!({"thread": "M5x0.8"})),
        ("report-save", json!({"directions": "6"})),
        ("other-sides", json!({})),
    ] {
        assert!(of_a_program(entry, &params), "{entry} {params}");
    }
}

/// A field with `null` is not given, and an unfilled text field is not sent.
#[test]
fn a_field_counts_when_it_has_a_value() {
    assert!(is_dialog(&json!({"a": 0, "b": ""}), &["a", "b"]));
    assert!(!is_dialog(&json!({"a": 0, "b": null}), &["a", "b"]));
    let s = json!({"properties": {
        "flag": {"type": "boolean"}, "n": {"type": "number", "default": 0},
        "typed": {"type": "number"}, "text": {"type": "string", "default": ""},
        "pick": {"type": "string", "default": "", "enum": ["", "yes"]},
        "at_times": {"type": "number", "default": 0, "x-solidcraft-visible-when": {"field": "pick", "eq": "yes"}}}});
    let mut sent = always_sent(&s);
    sent.sort_unstable();
    assert_eq!(sent, ["flag", "n", "pick"]);
}

/// The fix calls of a program's rating name the settings that it gave: nothing kept them for the fix.
#[test]
fn the_fix_calls_have_the_settings_of_the_rating() {
    let call = json!({"entry": "fix", "params": {"finding": 1}});
    let mut reply = json!({"findings": [{"fix_calls": [call]}, {"fix_calls": []}, {}]});
    let params = json!({"directions": "6", "tool_min_radius": 1, "language": "de", "verbose": true,
        "requirement": "score>=70"});
    with_settings(&mut reply, &params);
    assert_eq!(
        reply["findings"][0]["fix_calls"][0]["params"],
        json!({"finding": 1, "directions": "6", "tool_min_radius": 1})
    );
    let before = reply.clone();
    with_settings(&mut reply, &json!({}));
    assert_eq!(reply, before);
    // The rating that a fix replies with: its next fix has them too, and not the fix's own fields.
    let call = json!({"entry": "fix", "params": {"finding": 1}});
    let mut fixed = json!({"applied": true, "rating": {"findings": [{"fix_calls": [call]}]}});
    let params = json!({"finding": 4, "radius": 1.3, "like": true, "material": "brass-c360"});
    with_settings(&mut fixed, &params);
    assert_eq!(
        fixed["rating"]["findings"][0]["fix_calls"][0]["params"],
        json!({"finding": 1, "material": "brass-c360"})
    );
}

/// The sides that a run with `params` looks from; `shown` has the settings and the clicked side of the panel.
fn looks_from(params: &Value, shown: Option<&Value>) -> String {
    let (s, _) = intent::settings(&settings(params, shown), None).expect("settings");
    names(&s.directions)
}

/// CamCraftLabs#1631 and #1642 together: a call has its own settings and the defaults, whatever a person
/// clicked and saved.
#[test]
fn a_call_takes_neither_the_clicked_side_nor_the_saved_settings() {
    assert_eq!(looks_from(&json!({"finding": 3}), None), "+z");
    let own = json!({"finding": 3, "directions": "-x", "material": "brass-c360"});
    assert_eq!(looks_from(&own, None), "-x");
    let given = settings(&own, None);
    assert_eq!(given, json!({"directions": "-x", "material": "brass-c360"}));
}

/// A person's click keeps the side that they chose for the next run, with the saved settings.
#[test]
fn a_click_keeps_the_side_that_was_chosen() {
    let shown = json!({"directions": "6", "material": "brass-c360", "side": "-y"});
    let press = json!({"panel": "machinability", "event": "press"});
    assert!(!of_a_program("fix-row", &press));
    assert_eq!(looks_from(&press, Some(&shown)), "-y");
    let kept = settings(&press, Some(&shown));
    assert_eq!(
        (&kept["side"], &kept["material"]),
        (&shown["side"], &shown["material"])
    );
}

/// A run that names its own directions is checked from these: with a side that was clicked before it, and
/// the click after it still has its side.
#[test]
fn directions_that_a_run_names_go_over_a_clicked_side() {
    let shown = json!({"directions": "3axis", "side": "-y"});
    let press = json!({"panel": "machinability", "event": "press"});
    for (own, want) in [("6", "+z,-z,+x,-x,+y,-y"), ("3axis", "+z"), ("+x", "+x")] {
        let run = json!({"finding": 1, "directions": own});
        // The click first, then the run; then the run first, and the click after it.
        assert_eq!(looks_from(&press, Some(&shown)), "-y");
        assert_eq!(looks_from(&run, Some(&shown)), want);
        assert_eq!(looks_from(&press, Some(&shown)), "-y");
        assert_eq!(looks_from(&run, None), want);
    }
    // No directions are none of its own.
    let none = json!({"finding": 1, "directions": null});
    assert_eq!(looks_from(&none, Some(&shown)), "-y");
}
