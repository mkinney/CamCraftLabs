//! Seeded faults for the setup and operation-order rules of `audit_project`,
//! and the bounded line reader of the server.

use camcraft_audit::audit_nc::Rules;
use camcraft_audit::audit_project::audit;
use camcraft_audit::files::Access;
use camcraft_audit::rpc::serve_with_limit;
use camcraft_audit::tools::Server;
use serde_json::{Value, json};

fn stock(dx: f64, dz: f64) -> Value {
    json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": dx, "dy": 20.0, "dz": dz } } })
}

fn part(x: f64, z: f64) -> Value {
    json!({ "name": "part", "translation": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0],
        "facets": [[[-x, -5.0, 0.0], [x, -5.0, 0.0], [x, 5.0, z]]] })
}

fn tool() -> Value {
    json!({ "name": "T", "kind": "tool", "tool": {
        "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0, "feed": 1800.0, "rpm": 9500.0,
        "flutes": 4, "number": 1 } })
}

fn op(name: &str, order: i64, kind: &str) -> Value {
    json!({ "name": name, "kind": "operation", "operation": { "order": order, "tool": "T",
        "src": { "entity": { "name": "part" } }, "params": { kind: { "stepdown": 1.0 } } } })
}

fn found(entities: Vec<Value>) -> Vec<findings::Finding> {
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
fn clean_setup_and_order() {
    let e = vec![
        stock(20.0, 10.0),
        part(10.0, 8.0),
        tool(),
        op("R", 0, "pocket3d"),
        op("F", 1, "finish3d"),
    ];
    assert!(rules(e).is_empty());
}

#[test]
fn no_stock() {
    assert_eq!(rules(vec![tool(), op("R", 0, "pocket")]), ["PRJ-SET-01"]);
}

#[test]
fn part_wider_than_stock() {
    let e = vec![
        stock(10.0, 10.0),
        part(10.0, 8.0),
        tool(),
        op("R", 0, "pocket"),
    ];
    let f = found(e);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule_id, "PRJ-SET-02");
    let m = f[0].why.measured.clone().unwrap_or_default();
    assert!(
        m.starts_with("x:") && !m.contains("y:") && !m.contains("z:"),
        "{m}"
    );
}

#[test]
fn part_taller_than_stock() {
    let e = vec![
        stock(20.0, 4.0),
        part(10.0, 8.0),
        tool(),
        op("R", 0, "pocket"),
    ];
    assert_eq!(rules(e), ["PRJ-SET-02"]);
}

#[test]
fn rotated_stock_is_left_alone() {
    let mut s = stock(1.0, 1.0);
    s["rotation"] = json!([0.0, 0.5, 0.0, 0.5]);
    assert!(rules(vec![s, part(10.0, 8.0), tool(), op("R", 0, "pocket")]).is_empty());
}

#[test]
fn setup_names_a_missing_stock() {
    let s =
        json!({ "name": "Setup 1", "kind": "setup", "setup": { "stock": "Blank", "wcs": "G54" } });
    let e = vec![stock(20.0, 10.0), s, tool(), op("R", 0, "pocket")];
    assert_eq!(rules(e), ["PRJ-SET-03"]);
}

#[test]
fn finish_before_rough() {
    for (rough, finish) in [
        ("pocket3d", "finish3d"),
        ("profile_rough", "profile_finish"),
        ("groove_rough", "groove_finish"),
    ] {
        let e = vec![
            stock(20.0, 10.0),
            part(10.0, 8.0),
            tool(),
            op("F", 0, finish),
            op("R", 1, rough),
        ];
        assert_eq!(rules(e), ["PRJ-OPS-02"], "{rough}");
    }
}

#[test]
fn finish_before_rough_on_another_source_is_fine() {
    let mut f = op("F", 0, "finish3d");
    f["operation"]["src"]["entity"]["name"] = json!("other");
    let e = vec![
        stock(20.0, 10.0),
        part(10.0, 8.0),
        tool(),
        f,
        op("R", 1, "pocket3d"),
    ];
    assert!(rules(e).is_empty());
}

#[test]
fn oversize_line_is_answered_and_the_next_line_still_works() {
    let server = Server {
        rules: Rules::load(None).unwrap(),
        access: Access { root: None },
        harness: camcraft_audit::audit_toolpath::default_harness(),
    };
    let mut input = "x".repeat(5000);
    input.push('\n');
    input.push_str("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
    let mut out = Vec::new();
    let reader = std::io::BufReader::with_capacity(16, input.as_bytes());
    serve_with_limit(&server, reader, &mut out, 1000).unwrap();
    let lines: Vec<&str> = std::str::from_utf8(&out).unwrap().lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("-32600"), "{}", lines[0]);
    assert!(lines[1].contains("\"result\""), "{}", lines[1]);
}

#[test]
fn part_outside_on_the_low_side_only() {
    // Part z from -2 to 6 in a stock that starts at z=0; x and y fit.
    let mut p = part(5.0, 6.0);
    p["facets"] = json!([[[-5.0, -5.0, -2.0], [5.0, -5.0, 0.0], [5.0, 5.0, 6.0]]]);
    let f = found(vec![stock(20.0, 10.0), p, tool(), op("R", 0, "pocket")]);
    assert_eq!(f.len(), 1);
    let m = f[0].why.measured.clone().unwrap_or_default();
    assert!(m.starts_with("z:") && !m.contains("x:"), "{m}");
    // And on -x only.
    let mut p = part(5.0, 6.0);
    p["facets"] = json!([[[-11.0, -5.0, 0.0], [5.0, -5.0, 0.0], [5.0, 5.0, 6.0]]]);
    let m = found(vec![stock(20.0, 10.0), p, tool(), op("R", 0, "pocket")])[0]
        .why
        .measured
        .clone()
        .unwrap_or_default();
    assert!(m.starts_with("x:"), "{m}");
}

#[test]
fn two_stocks_each_holding_its_part_is_clean() {
    let mut s2 = stock(20.0, 10.0);
    s2["name"] = json!("Stock 2");
    s2["translation"] = json!([100.0, 0.0, 0.0]);
    let mut b = part(5.0, 6.0);
    b["name"] = json!("partB");
    b["facets"] = json!([[[95.0, -5.0, 0.0], [105.0, -5.0, 0.0], [105.0, 5.0, 6.0]]]);
    let mut ob = op("RB", 1, "pocket");
    ob["operation"]["src"]["entity"]["name"] = json!("partB");
    let e = vec![
        stock(20.0, 10.0),
        s2,
        part(5.0, 6.0),
        b,
        tool(),
        op("RA", 0, "pocket"),
        ob,
    ];
    assert!(rules(e).is_empty());
}

#[test]
fn rotation_with_a_non_number_is_left_alone() {
    let mut s = stock(1.0, 1.0);
    s["rotation"] = json!([0.0, 0.0, 0.0, 1.0, "x"]);
    assert!(rules(vec![s, part(10.0, 8.0), tool(), op("R", 0, "pocket")]).is_empty());
}

#[test]
fn two_setups_restarting_order_are_not_compared() {
    let setup = |n: &str| json!({ "name": n, "kind": "setup", "setup": { "stock": "Stock" } });
    let e = vec![
        stock(20.0, 10.0),
        part(5.0, 6.0),
        tool(),
        setup("S1"),
        setup("S2"),
        op("R1", 0, "pocket3d"),
        op("R2", 1, "pocket3d"),
        op("R3", 2, "pocket3d"),
        op("F1", 3, "finish3d"),
        op("R4", 0, "pocket3d"),
        op("F2", 1, "finish3d"),
    ];
    assert!(rules(e).is_empty());
}
