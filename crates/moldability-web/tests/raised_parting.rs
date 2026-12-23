//! CamCraftLabs#971: the page's answer has the reason of a parting plane raised over a rounded
//! lower edge (`parting_note`), and none for a plane that was given or a sharp lower edge.
//! Provenance: our own tests on our own parts.

use moldability_web::check_json;
use serde_json::{Value, json};

fn run(part: &str, options: &Value) -> Value {
    let path = format!("{}/../../data/mold/{part}.step", env!("CARGO_MANIFEST_DIR"));
    let file = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let out: Value =
        serde_json::from_str(&check_json("part.step", &file, &options.to_string())).expect("json");
    assert_eq!(out["ok"], true, "{part}: {}", out["error"]);
    out
}

#[test]
fn a_raised_parting_plane_has_its_note() {
    let out = run("test-parts/rounded_box", &json!({}));
    let check = &out["check"];
    assert!((check["parting"].as_f64().expect("parting") - 2.0).abs() < 1e-6);
    let note = check["parting_note"].as_str().expect("note");
    assert!(
        note.contains("stands at 2.00 mm, raised from the part's lowest point at 0.00 mm"),
        "{note}"
    );
}

#[test]
fn a_plane_that_was_not_raised_has_no_note() {
    for (part, options) in [
        ("test-parts/rounded_box", json!({"parting": 2})),
        ("parts/clean", json!({})),
    ] {
        assert!(
            run(part, &options)["check"]["parting_note"].is_null(),
            "{part}"
        );
    }
}
