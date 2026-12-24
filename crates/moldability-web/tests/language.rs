//! The language of the page's answers (CamCraftLabs#1107). That a language changes no finding is
//! tested on every stored part in crates/mold/tests/languages.rs. Provenance: our own tests.

use moldability_web::report::{choices_in_json, languages};
use moldability_web::{check_json, choices_json};
use serde_json::{Value, json};
use std::path::PathBuf;

fn check(options: Value) -> Value {
    let part =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/mold/parts/undercut.step");
    let bytes = std::fs::read(part).expect("undercut");
    serde_json::from_str(&check_json("undercut.step", &bytes, &options.to_string())).expect("json")
}

fn whats(answer: &Value) -> Vec<&str> {
    let findings = answer["check"]["report"]["findings"].as_array();
    findings
        .expect("findings")
        .iter()
        .filter_map(|f| f["what"].as_str())
        .collect()
}

#[test]
fn the_answers_are_in_the_language_of_the_options_and_english_after_it() {
    let english = check(json!({}));
    assert!(!whats(&english).is_empty());
    for (tag, _) in languages().skip(1) {
        let own = check(json!({ "language": tag }));
        assert_eq!(own["ok"], true, "{tag}: {}", own["error"]);
        for (a, b) in whats(&own).iter().zip(whats(&english)) {
            assert_ne!(*a, b, "{tag}");
        }
        assert_ne!(own["check"]["checks"], english["check"]["checks"], "{tag}");
        assert_ne!(
            own["cards"][0]["closeup"], english["cards"][0]["closeup"],
            "{tag}"
        );
        // The next answer without a language is English again.
        assert_eq!(check(json!({})), english, "after {tag}");
    }
    assert_eq!(check(json!({ "language": "en" })), english);
    assert_eq!(check(json!({ "language": "" })), english);
}

#[test]
fn an_unknown_language_is_refused() {
    let out = check(json!({ "language": "xx" }));
    assert_eq!(out["ok"], false);
    let error = out["error"].as_str().unwrap_or_default();
    assert!(
        error.starts_with("language 'xx': use one of en, de, "),
        "{error}"
    );
}

#[test]
fn the_lists_have_the_same_ids_in_each_language() {
    let english: Value = serde_json::from_str(&choices_json()).expect("json");
    let tags: Vec<&str> = languages().map(|(tag, _)| tag).collect();
    assert!(
        tags.starts_with(&["en", "de"]) && tags.contains(&"nl"),
        "{tags:?}"
    );
    let ids = |c: &Value| -> Vec<Value> {
        let of = |p: &Value| json!([p["id"], p["materials"].as_array().map(Vec::len)]);
        c["processes"]
            .as_array()
            .expect("list")
            .iter()
            .map(of)
            .collect()
    };
    for (n, tag) in tags.iter().enumerate() {
        assert_eq!(english["languages"][n]["id"], *tag);
        let options = json!({ "language": tag }).to_string();
        let own: Value = serde_json::from_str(&choices_in_json(&options)).expect("json");
        assert_eq!(own["ok"], true, "{tag}: {}", own["error"]);
        assert_eq!(ids(&own), ids(&english), "{tag}");
        assert_eq!(
            own["processes"] == english["processes"],
            *tag == "en",
            "{tag}"
        );
    }
}
