//! What the scan leaves out, with its reason: a feature with no numeric input (a mirror, a
//! loft), a sketch with no dimension, a text input (a tapped hole's thread size), a zero, an expression, a driven dimension
//! and an input that does not evaluate. The scan does not fail on any of them. CamCraftLabs#742.

use make_parametric_plugin::skip::Reason;
use serde_json::{Value, json};

fn doc() -> Value {
    json!({"timeline": [
        {"id": 1, "name": "Base", "type": "BoxFeature"},
        {"id": 2, "name": "Tapped", "type": "HoleFeature"},
        {"id": 3, "name": "Mirror1", "type": "MirrorFeature"},
        {"id": 4, "name": "Loft1", "type": "LoftFeature"},
        {"id": 5, "name": "Sketch1", "type": "Sketch"},
        {"id": 6, "name": "Profile", "type": "Sketch"}
    ]})
}

fn details() -> Vec<Value> {
    vec![
        json!({"id": 5, "name": "Sketch1", "constraints": [
            {"id": "k1", "name": "LinearDimension", "type": "distance_x", "param": "d9", "expression": "w"},
            {"id": "k2", "name": "RadialDimension", "type": "radius", "param": "d10", "expression": "8"}
        ]}),
        json!({"id": 6, "name": "Profile", "constraints": []}),
    ]
}

fn row(name: &str, owner: &str, input: &str, expression: &str, unit: &str, value: Value) -> Value {
    json!({"name": name, "expression": expression, "unit": unit, "value": value,
           "error": null, "source": "feature", "feature": owner, "input": input})
}

fn list() -> Value {
    let mut thread = row("d6", "Tapped", "Thread", "M6x1", "text", Value::Null);
    thread["text"] = json!("M6x1");
    let mut broken = row("d7", "Tapped", "Thread depth", "12", "mm", Value::Null);
    broken["error"] = json!("does not evaluate");
    let mut dim = row("d9", "", "", "w", "mm", json!(20.0));
    dim["source"] = json!("sketch");
    dim.as_object_mut().map(|o| o.remove("feature"));
    let mut driven = row("d10", "", "", "8", "mm", json!(8.0));
    driven["source"] = json!("driven");
    driven["read_only"] = json!(true);
    driven.as_object_mut().map(|o| o.remove("feature"));
    json!({"parameters": [
        {"name": "w", "expression": "20", "unit": "mm", "value": 20.0, "source": "user"},
        row("d1", "Base", "Length", "40", "mm", json!(40.0)),
        row("d2", "Base", "Width", "w", "mm", json!(20.0)),
        row("d3", "Base", "Height", "10", "mm", json!(10.0)),
        row("d4", "Tapped", "Diameter", "5", "mm", json!(5.0)),
        row("d5", "Tapped", "Depth", "0", "mm", json!(0.0)),
        thread,
        broken,
        dim,
        driven
    ]})
}

#[test]
fn each_left_out_input_and_feature_has_its_reason() {
    let skipped = make_parametric_plugin::skipped_replies(&doc(), &details(), &list());
    let got: Vec<(&str, &str, Reason)> = skipped
        .iter()
        .map(|s| (s.owner.as_str(), s.field.as_str(), s.reason))
        .collect();
    assert_eq!(
        got,
        [
            ("Base", "Width", Reason::Expression),
            ("Tapped", "Depth", Reason::Zero),
            ("Tapped", "Thread", Reason::Text),
            ("Tapped", "Thread depth", Reason::Error),
            ("Sketch1", "LinearDimension", Reason::Expression),
            ("Sketch1", "RadialDimension", Reason::Driven),
            ("Mirror1", "", Reason::NoNumericInput),
            ("Loft1", "", Reason::NoNumericInput),
            ("Profile", "", Reason::NoDimension),
        ]
    );
    // A user parameter is the design's own, not a left-out input.
    assert!(skipped.iter().all(|s| s.param != "w"));
}

#[test]
fn the_scan_reply_says_why_in_words_and_the_groups_are_still_there() {
    let (d, x, l) = (doc(), details(), list());
    let groups = make_parametric_plugin::scan_replies(&d, &x, &l);
    let skipped = make_parametric_plugin::skipped_replies(&d, &x, &l);
    let reply = make_parametric_plugin::scan_reply(&groups, &skipped);
    let mirror = reply["skipped"]
        .as_array()
        .and_then(|a| a.iter().find(|s| s["owner"] == "Mirror1"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(mirror["reason"], "no_numeric_input");
    assert_eq!(mirror["type"], "Mirror");
    assert!(mirror["why"].as_str().is_some_and(|w| w.contains("0.67")));
    // A sketch can have numbers: the reply says how to get them, not that there are none.
    let profile = reply["skipped"]
        .as_array()
        .and_then(|a| a.iter().find(|s| s["owner"] == "Profile"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(profile["reason"], "no_dimension");
    assert!(
        profile["why"]
            .as_str()
            .is_some_and(|w| w.contains("Add a dimension"))
    );
    // Length 40, Height 10 and the hole's diameter 5 are still offered.
    assert_eq!(reply["inputs"], 3);
}

#[test]
fn each_reason_has_its_text() {
    for r in [
        Reason::Expression,
        Reason::Text,
        Reason::Driven,
        Reason::Error,
        Reason::Zero,
        Reason::Failing,
        Reason::NotRead,
        Reason::UnknownDimension,
        Reason::NoDimension,
        Reason::NoNumericInput,
    ] {
        assert_ne!(make_parametric_plugin::text::t(r.key()), r.key());
        assert!(r.key().ends_with(r.code()));
    }
}
