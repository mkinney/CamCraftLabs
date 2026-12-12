//! What a move does between its two ends (CamCraftLabs#93): the sides of an
//! arc against the machine's stroke (PRJ-SET-08), and a plunge through thin
//! stock (PRJ-OPS-06). Our own tests; no outside source.

use camcraft_audit::sheet::audit;
use serde_json::{Value, json};

/// The findings on one operation with this one move, on a stock of 40 x 40 x
/// `dz` (X and Y from -20 to 20, Z from 0) and a machine with these strokes
/// along X and Y.
fn found(mv: &Value, dz: f64, stroke: [f64; 2], center_cutting: bool) -> Vec<String> {
    let doc = json!({ "version": 98,
        "machine": { "path": "x", "machine": { "model": "M", "axes": [
            { "name": "X", "travel": [0.0, stroke[0]] },
            { "name": "Y", "travel": [0.0, stroke[1]] }] } },
        "entities": [
            { "name": "P", "kind": "operation", "operation": { "order": 0, "tool": "T",
                "params": { "pocket": { "feed": 600.0, "plunge_feed": 300.0 } },
                "cache": { "moves": [mv] } } },
            { "name": "T", "kind": "tool", "tool": { "kind": "end_mill", "diameter": 6.0,
                "corner_r": 0.0, "flute_len": 15.0, "shank_len": 10.0, "holder_d": 40.0,
                "holder_len": 30.0, "feed": 600.0, "rpm": 9500.0, "flutes": 4, "number": 1,
                "center_cutting": center_cutting } },
            { "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
                "rotation": [0.0, 0.0, 0.0, 1.0],
                "stock": { "box": { "dx": 40.0, "dy": 40.0, "dz": dz } } }] });
    audit(&doc.to_string(), "p.camproj", None, None)
        .unwrap()
        .into_iter()
        .map(|f| format!("{}: {}", f.rule_id, f.what))
        .collect()
}

/// The axes that are too short for an arc about X0 Y0.
fn short(from: [f64; 2], to: [f64; 2], ccw: bool, stroke: [f64; 2]) -> String {
    let mv = json!({ "kind": "feed", "from": [from[0], from[1], 5.0], "to": [to[0], to[1], 5.0],
        "feed": 600.0, "arc": { "center": [0.0, 0.0], "ccw": ccw, "plane": "xy" } });
    let found = found(&mv, 10.0, stroke, true);
    assert!(
        found.iter().all(|f| f.starts_with("PRJ-SET-08")),
        "{found:?}"
    );
    ["X", "Y"]
        .into_iter()
        .filter(|a| found.iter().any(|f| f.contains(&format!(" along {a},"))))
        .collect()
}

#[test]
fn a_full_circle_needs_its_whole_diameter_on_both_axes() {
    let at = [100.0, 0.0];
    for ccw in [true, false] {
        assert_eq!(short(at, at, ccw, [150.0, 150.0]), "XY");
        assert_eq!(short(at, at, ccw, [199.0, 201.0]), "X");
        assert_eq!(short(at, at, ccw, [201.0, 199.0]), "Y");
        assert_eq!(short(at, at, ccw, [200.0, 200.0]), "");
    }
}

#[test]
fn a_part_of_a_circle_needs_only_the_sides_it_passes() {
    // From (80, 60) over Y100 to (-80, 60): 160 along X and 40 along Y, with
    // both ends at Y60.
    let (a, b) = ([80.0, 60.0], [-80.0, 60.0]);
    for (from, to, ccw) in [(a, b, true), (b, a, false)] {
        assert_eq!(short(from, to, ccw, [161.0, 39.0]), "Y");
        assert_eq!(short(from, to, ccw, [161.0, 41.0]), "");
    }
    // The other way round it passes X100, X-100 and Y-100: 200 and 160.
    assert_eq!(short(a, b, false, [199.0, 159.0]), "XY");
    assert_eq!(short(a, b, false, [201.0, 161.0]), "");
    // Past X100, with both ends at X60.
    let (a, b) = ([60.0, -80.0], [60.0, 80.0]);
    assert_eq!(short(a, b, true, [39.0, 161.0]), "X");
    assert_eq!(short(a, b, true, [41.0, 161.0]), "");
}

#[test]
fn a_plunge_through_thin_stock_is_judged_inside_it() {
    let plunges = |x: f64, from: f64, to: f64, dz: f64, center: bool| {
        let mv = json!({ "kind": "plunge", "from": [x, 0.0, from], "to": [x, 0.0, to],
            "feed": 300.0 });
        // A plunge that misses the stock also cuts air (PRJ-OPS-04).
        found(&mv, dz, [500.0, 500.0], center)
            .iter()
            .filter(|f| f.starts_with("PRJ-OPS-06"))
            .count()
    };
    for dz in [0.12, 0.14, 0.16, 0.2, 10.0] {
        for to in [0.0, -1.0] {
            assert_eq!(plunges(0.0, dz + 1.0, to, dz, false), 1, "{dz} to Z{to}");
            assert_eq!(plunges(30.0, dz + 1.0, to, dz, false), 0, "beside {dz}");
            assert_eq!(plunges(0.0, dz + 1.0, to, dz, true), 0, "a centre edge");
        }
    }
    // Into the thin stock and not through it.
    assert_eq!(plunges(0.0, 1.0, 0.06, 0.12, false), 1);
    // Above the stock, and only down to its top.
    assert_eq!(plunges(0.0, 2.0, 1.0, 0.12, false), 0);
    assert_eq!(plunges(0.0, 1.0, 0.12, 0.12, false), 0);
}
