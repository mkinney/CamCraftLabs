//! The `.camproj` reader on own, invented project files (CamCraftLabs#23,
//! #95): the shapes come from the project, never from the case file.

use super::*;

fn proj() -> String {
    r#"{
  "entities": [
    { "kind": "tool", "name": "BN-0600", "tool": {
        "kind": "ball_nose", "diameter": 6.0, "flute_len": 60.0,
        "shank_d": 6.0, "shank_len": 40.0, "holder_d": 44.0, "holder_len": 35.0 } },
    { "kind": "tool", "name": "EM-0600", "tool": {
        "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0,
        "shank_d": 8.0, "shank_len": 40.0 } },
    { "kind": "stock", "stock": { "cylinder": { "diameter": 22.0, "height": 20.0 } } },
    { "kind": "operation", "name": "Cut", "operation": { "order": 0 } }
  ],
  "machine": { "machine": { "spindle_d": 90.0, "spindle_len": 110.0 } }
}"#
    .to_string()
}

#[test]
fn the_tool_entity_becomes_a_tool_spec() {
    let t = tool(&proj(), "BN-0600").expect("tool");
    assert_eq!(
        t,
        ToolSpec {
            kind: CutterKind::BallNose,
            diameter: 6.0,
            corner_r: 0.0,
            flute_len: 60.0,
            shank_d: 6.0,
            shank_len: 40.0,
            holder_d: 44.0,
            holder_len: 35.0,
        }
    );
    // CamCraft's tool entity calls a flat end mill `end_mill`; no holder stated.
    let t = tool(&proj(), "EM-0600").expect("tool");
    assert_eq!(t.kind, CutterKind::FlatEnd);
    assert_eq!((t.holder_d, t.holder_len), (0.0, 0.0));
}

#[test]
fn an_unknown_tool_or_kind_is_refused_by_name() {
    let e = tool(&proj(), "NOPE").expect_err("no such tool").to_string();
    assert!(e.contains("NOPE") && e.contains("camproj"), "{e}");
    let j = proj().replace("ball_nose", "plasma_torch");
    let e = tool(&j, "BN-0600").expect_err("kind").to_string();
    assert!(
        e.contains("unknown cutter kind") && e.contains("plasma_torch"),
        "{e}"
    );
    let j = proj().replace(
        "\"diameter\": 6.0, \"flute_len\": 60.0",
        "\"diameter\": \"six\"",
    );
    let e = tool(&j, "BN-0600").expect_err("number").to_string();
    assert!(e.contains("diameter is not a number"), "{e}");
}

#[test]
fn the_spindle_body_comes_from_the_machine_or_is_absent() {
    assert_eq!(spindle(&proj()).expect("spindle"), Some((90.0, 110.0)));
    let none = proj().replace(
        r#""machine": { "machine": { "spindle_d": 90.0, "spindle_len": 110.0 } }"#,
        r#""machine": { "machine": {} }"#,
    );
    assert_eq!(spindle(&none).expect("no spindle stated"), None);
    let one = proj().replace(r#""spindle_len": 110.0"#, r#""spindle_len": 0.0"#);
    let e = spindle(&one).expect_err("half a spindle").to_string();
    assert!(
        e.contains("spindle_d and spindle_len must be positive"),
        "{e}"
    );
    let lone = proj().replace(r#""spindle_d": 90.0, "#, "");
    let e = spindle(&lone).expect_err("only a length").to_string();
    assert!(e.contains("spindle_len without spindle_d"), "{e}");
}

#[test]
fn the_stock_entity_is_a_box_or_a_cylinder() {
    assert_eq!(
        stock(&proj()).expect("stock"),
        Some(Stock::Cylinder {
            diameter: 22.0,
            height: 20.0
        })
    );
    let boxy = r#"{"entities":[{"kind":"stock","stock":{"box":{"dx":60.0,"dy":30.0,"dz":30.0}}}]}"#;
    assert_eq!(
        stock(boxy).expect("box"),
        Some(Stock::Box {
            dx: 60.0,
            dy: 30.0,
            dz: 30.0
        })
    );
    assert_eq!(stock(r#"{"entities":[]}"#).expect("no stock"), None);
    let weird = r#"{"entities":[{"kind":"stock","stock":{"sphere":{"d":5.0}}}]}"#;
    let e = stock(weird).expect_err("neither").to_string();
    assert!(e.contains("neither a box nor a cylinder"), "{e}");
    let bad = r#"{"entities":[{"kind":"stock","stock":{"box":{"dx":"big"}}}]}"#;
    let e = stock(bad).expect_err("number").to_string();
    assert!(e.contains("dx is not a number"), "{e}");
}

#[test]
fn broken_json_is_a_camproj_error() {
    let e = tool("{", "T").expect_err("json").to_string();
    assert!(e.starts_with("camproj: "), "{e}");
    let e = tool(r#"{"entities":{}}"#, "T")
        .expect_err("no array")
        .to_string();
    assert!(e.contains("no entities array"), "{e}");
}
