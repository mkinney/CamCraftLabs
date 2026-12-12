//! The order of the operations on one hole (PRJ-OPS-08, CamCraftLabs#93) in a
//! project with two setups: the same X and Y in another setup is another
//! hole. Our own tests; no outside source.

use camcraft_audit::sheet::audit;
use serde_json::json;

/// The findings on drill cycles `(name, kind, setup)` in this program order,
/// all at X0 Y0 of their own setup. Each setup has its own stock.
fn found(ops: &[(&str, &str, Option<&str>)]) -> Vec<(String, String)> {
    let mut entities = vec![
        json!({ "name": "T", "kind": "tool", "tool": { "kind": "drill",
        "diameter": 6.0, "flute_len": 15.0, "feed": 600.0, "rpm": 9500.0, "flutes": 2,
        "number": 1 } }),
    ];
    for (setup, stock, x) in [("S1", "A", 0.0), ("S2", "B", 100.0)] {
        entities.push(json!({ "name": setup, "kind": "setup", "setup": { "stock": stock } }));
        entities.push(
            json!({ "name": stock, "kind": "stock", "translation": [x, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "stock": { "box": { "dx": 40.0, "dy": 40.0, "dz": 10.0 } } }),
        );
    }
    for (order, (name, kind, setup)) in ops.iter().enumerate() {
        let mut op = json!({ "name": name, "kind": "operation", "operation": { "order": order,
            "tool": "T", "params": { "drill": { "feed": 100.0 } }, "cache": {
                "moves": [{ "kind": "plunge", "from": [0.0, 0.0, 10.0], "to": [0.0, 0.0, 2.0],
                    "feed": 100.0 }],
                "cycles": [{ "kind": kind, "xy": [0.0, 0.0], "entry_z": 10.0, "bottom_z": 2.0,
                    "dwell": 0.0 }] } } });
        if let Some(s) = setup {
            op["operation"]["setup"] = json!(s);
        }
        entities.push(op);
    }
    let project = json!({ "version": 98, "entities": entities }).to_string();
    audit(&project, "p.camproj", None, None)
        .unwrap()
        .into_iter()
        .filter(|f| f.rule_id == "PRJ-OPS-08")
        .map(|f| (f.rule_id, f.what))
        .collect()
}

const S1: Option<&str> = Some("S1");
const S2: Option<&str> = Some("S2");

#[test]
fn a_hole_of_another_setup_does_not_excuse_the_wrong_order() {
    let tap = [("Tap", "tap", S2), ("Late", "drill", S2)];
    let alone = found(&tap);
    assert_eq!(alone.len(), 1, "{alone:?}");
    assert!(alone[0].1.contains("`Tap` taps a hole that `Late` drills"));
    // The drill in the other stock changes nothing.
    assert_eq!(found(&[("Other", "drill", S1), tap[0], tap[1]]), alone);

    let spot = [("Drill", "drill", S2), ("Late", "spot", S2)];
    let alone = found(&spot);
    assert_eq!(alone.len(), 1, "{alone:?}");
    assert!(alone[0].1.contains("`Late` spots a hole that `Drill`"));
    assert_eq!(found(&[("Other", "spot", S1), spot[0], spot[1]]), alone);
}

#[test]
fn the_right_order_within_the_setup_still_excuses_a_later_cycle() {
    // A pilot drill or a spot in the same setup; an operation that names no
    // setup may be in this one, so nothing is certain.
    for setup in [S2, None] {
        let tap = [("Tap", "tap", S2), ("Late", "drill", S2)];
        assert!(found(&[("Pilot", "drill", setup), tap[0], tap[1]]).is_empty());
        let spot = [("Drill", "drill", S2), ("Late", "spot", S2)];
        assert!(found(&[("First", "spot", setup), spot[0], spot[1]]).is_empty());
    }
}
