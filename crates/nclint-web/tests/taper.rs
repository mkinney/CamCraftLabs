//! The taper check of the page (CamCraftLabs#1086): the machine list, and the answers for a
//! program with and without its three inputs.

use nclint_web::taper::{machines_json, taper_json};
use serde_json::{Value, json};

const FORTY: &str = "G92 X0. Y0.\nG51 T40.\nG01 X10.\nG50\nM02\n";

fn ask(control: &str, machine: &str, thickness: &str, setup: &str, program: &str) -> Value {
    let request = json!({
        "control": control, "machine": machine, "thickness": thickness, "setup": setup,
    });
    serde_json::from_str(&taper_json(&request.to_string(), program)).expect("valid JSON")
}

#[test]
fn the_machines_have_their_setups_and_a_control_that_the_page_has() {
    let list: Value = serde_json::from_str(&machines_json()).expect("valid JSON");
    let list = list.as_array().expect("array");
    let robofil = list
        .iter()
        .find(|m| m["id"] == "robofil-240")
        .expect("robofil-240");
    assert_eq!(robofil["units"], "mm");
    assert_eq!(robofil["setups"][0], "standard");
    assert_eq!(robofil["setups"].as_array().map(Vec::len), Some(3));
    let controls: Vec<&str> = camcraft_nclint::RuleSet::builtin_controls().collect();
    for m in list {
        if let Some(c) = m["control"].as_str() {
            assert!(controls.contains(&c), "{c}");
        }
        // Every setup in the list picks itself.
        for s in m["setups"].as_array().expect("setups") {
            let control = m["control"].as_str().unwrap_or("charmilles-wedm");
            let id = m["id"].as_str().expect("id");
            let r = ask(control, id, "1", s.as_str().expect("text"), "M02\n");
            assert_eq!(r["ok"], true, "{id} {s}: {r}");
        }
    }
}

#[test]
fn forty_degrees_is_a_finding_without_the_kit_and_none_with_it() {
    let r = ask("charmilles-wedm", "robofil-240", "50", "standard", FORTY);
    assert_eq!(r["items"][0]["severity"], "error");
    assert_eq!(r["items"][0]["line"], 2);
    assert!(
        r["items"][0]["source"]
            .as_str()
            .is_some_and(|s| s.contains("p. 2.19"))
    );
    assert_eq!(r["items"][0]["suggest"].as_array().map(Vec::len), Some(2));
    let kit = "taper extension kit, up to 45 deg";
    let r = ask("charmilles-wedm", "robofil-240", "50", kit, FORTY);
    assert_eq!(r["items"], json!([]));
    assert!(r["summary"].as_str().is_some_and(|s| s.contains("`T40.`")));
}

#[test]
fn a_missing_input_is_a_note_and_a_wrong_one_an_error() {
    for (machine, thickness) in [("", ""), ("", "50"), ("robofil-240", "")] {
        let r = ask("charmilles-wedm", machine, thickness, "standard", FORTY);
        assert_eq!(r["items"][0]["severity"], "note", "{machine} {thickness}");
    }
    for (control, thickness) in [("charmilles-wedm", "thick"), ("sodick-edm", "50")] {
        let r = ask(control, "robofil-240", thickness, "standard", FORTY);
        assert_eq!(r["ok"], false, "{control} {thickness}");
    }
    let bad: Value = serde_json::from_str(&taper_json("{", FORTY)).expect("valid JSON");
    assert_eq!(bad["ok"], false);
}

#[test]
fn a_mill_control_has_no_taper_check() {
    let r = ask("haas-ngc-mill", "", "", "", FORTY);
    assert_eq!(
        r,
        json!({ "ok": true, "wire": false, "items": [], "summary": null })
    );
}
