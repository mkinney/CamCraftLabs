//! Seeded faults for the feeds-and-speeds rules and the stepover rule of
//! `audit_project`: one clean project, one fault for each rule.

use camcraft_audit::audit_project::audit;
use serde_json::{Value, json};

fn tool(kind: &str) -> Value {
    json!({ "name": "T", "kind": "tool", "tool": { "kind": kind, "diameter": 6.0,
        "flute_len": 15.0, "feed": 1800.0, "rpm": 9500.0, "flutes": 4, "number": 1 } })
}

fn op(kind: &str, extra: Value) -> Value {
    let mut params = json!({ "feed": 1200.0, "plunge_feed": 300.0, "stepover": 2.0 });
    for (k, v) in extra.as_object().cloned().unwrap_or_default() {
        params[k] = v;
    }
    json!({ "name": "Op", "kind": "operation", "operation": {
        "order": 0, "tool": "T", "params": { kind: params } } })
}

fn found(entities: Vec<Value>) -> Vec<findings::Finding> {
    let mut entities = entities;
    entities.push(json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } }));
    let text = json!({ "version": 88, "entities": entities }).to_string();
    let found = audit(&text, "p.camproj", None).unwrap();
    for f in &found {
        f.validate().unwrap_or_else(|e| panic!("form: {e}"));
    }
    found
}

fn rules(entities: Vec<Value>) -> Vec<String> {
    found(entities).into_iter().map(|f| f.rule_id).collect()
}

#[test]
fn clean_speeds() {
    assert!(rules(vec![tool("end_mill"), op("pocket", json!({}))]).is_empty());
}

#[test]
fn no_spindle_speed() {
    for rpm in [json!(0.0), json!(-5.0), json!(null)] {
        let mut t = tool("end_mill");
        t["tool"]["rpm"] = rpm;
        assert_eq!(rules(vec![t, op("pocket", json!({}))]), ["PRJ-FS-01"]);
    }
    let mut t = tool("end_mill");
    t["tool"].as_object_mut().unwrap().remove("rpm");
    assert_eq!(rules(vec![t, op("pocket", json!({}))]), ["PRJ-FS-01"]);
}

#[test]
fn no_tool_feed_shows_the_formula_record() {
    let mut t = tool("drill");
    t["tool"]["feed"] = json!(0.0);
    let f = found(vec![t, op("drill", json!({ "stepover": null }))]);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule_id, "PRJ-FS-01");
    assert_eq!(f[0].why.measured.as_deref(), Some("0"));
    let doc = f[0].why.source.document.as_deref().unwrap();
    assert!(doc.contains("spindle-speed-feed"), "{doc}");
}

#[test]
fn tools_without_a_spindle_are_left_alone() {
    for kind in ["probe", "electrode", "turning", "wire"] {
        let mut t = tool(kind);
        t["tool"]["rpm"] = json!(0.0);
        t["tool"]["feed"] = json!(0.0);
        t["tool"].as_object_mut().unwrap().remove("flutes");
        assert!(rules(vec![t, op("pocket", json!({}))]).is_empty(), "{kind}");
    }
}

#[test]
fn milling_tool_without_flutes() {
    for kind in ["end_mill", "ball_nose", "bull_nose", "taper", "thread_mill"] {
        let mut t = tool(kind);
        t["tool"]["flutes"] = json!(0);
        assert_eq!(
            rules(vec![t, op("pocket", json!({}))]),
            ["PRJ-FS-02"],
            "{kind}"
        );
    }
}

#[test]
fn drills_need_no_flute_count() {
    let mut t = tool("drill");
    t["tool"].as_object_mut().unwrap().remove("flutes");
    assert!(rules(vec![t, op("drill", json!({}))]).is_empty());
}

#[test]
fn operation_feed_of_zero_or_text() {
    for (key, bad) in [
        ("feed", json!(0.0)),
        ("plunge_feed", json!(-1.0)),
        ("feed", json!("fast")),
    ] {
        let ids = rules(vec![tool("end_mill"), op("pocket", json!({ key: bad }))]);
        assert_eq!(ids, ["PRJ-FS-03"], "{key}");
    }
    // A key that the operation does not carry is not a fault.
    let e = op("pocket", json!({ "plunge_feed": null }));
    assert!(rules(vec![tool("end_mill"), e]).is_empty());
}

#[test]
fn stepover_wider_than_the_tool() {
    let f = found(vec![
        tool("end_mill"),
        op("pocket", json!({ "stepover": 7.0 })),
    ]);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule_id, "PRJ-OPS-03");
    assert_eq!(f[0].why.measured.as_deref(), Some("stepover 7"));
    assert_eq!(f[0].why.limit.as_deref(), Some("tool diameter 6"));
}

#[test]
fn stepover_equal_to_the_diameter_and_other_kinds_are_left_alone() {
    let e = op("pocket", json!({ "stepover": 6.0 }));
    assert!(rules(vec![tool("end_mill"), e]).is_empty());
    // `contour` has no stepover; `trochoidal_slot` has its own `step`.
    let e = op("contour", json!({ "stepover": 70.0 }));
    assert!(rules(vec![tool("end_mill"), e]).is_empty());
}
