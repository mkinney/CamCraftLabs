//! The press of the page (CamCraftLabs#972): the choices list the injection presses, and a check
//! with a `machine` option adds its shot, clamp and size findings and a `press` line.
//! Provenance: our own tests.

use moldability_web::{check_json, choices_json};
use serde_json::{Value, json};

fn clean() -> Vec<u8> {
    let path = format!(
        "{}/../../data/mold/parts/clean.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn run(options: &Value) -> Value {
    serde_json::from_str(&check_json("clean.step", &clean(), &options.to_string())).expect("json")
}

fn rules(out: &Value) -> Vec<String> {
    out["check"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str().map(String::from))
        .collect()
}

#[test]
fn the_choices_list_the_small_presses() {
    let c: Value = serde_json::from_str(&choices_json()).expect("json");
    let ids: Vec<&str> = c["machines"]
        .as_array()
        .expect("machines")
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    for id in ["buster-beagle-mk2", "emco-999", "morgan-g100t"] {
        assert!(ids.contains(&id), "{id} in {ids:?}");
    }
}

#[test]
fn a_check_on_a_press_adds_its_findings_and_line() {
    let plain = run(&json!({}));
    assert_eq!(plain["ok"], true, "{}", plain["error"]);
    assert!(plain["check"]["press"].is_null());
    let on = run(&json!({ "machine": "buster-beagle-mk2" }));
    assert_eq!(on["ok"], true, "{}", on["error"]);
    let line = on["check"]["press"]["line"].as_str().expect("line");
    assert!(line.contains("Buster Beagle MK2"), "{line}");
    assert!(rules(&on).contains(&"MOLD-CLAMP".to_string()));
    assert!(!rules(&plain).contains(&"MOLD-CLAMP".to_string()));
    let marks = on["check"]["marks"].as_array().expect("marks");
    assert_eq!(marks.len(), rules(&on).len());
    assert!(marks.iter().all(|m| m["group"].is_number()));
}

#[test]
fn an_empty_machine_is_no_press() {
    let out = run(&json!({ "machine": "" }));
    assert_eq!(out["ok"], true, "{}", out["error"]);
    assert!(out["check"]["press"].is_null());
}

#[test]
fn an_unknown_press_is_an_error() {
    let out = run(&json!({ "machine": "no-such-press" }));
    assert_eq!(out["ok"], false);
}
