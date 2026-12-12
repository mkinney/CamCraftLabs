//! Good projects whose numbers are in another frame than plain XY work
//! (CamCraftLabs#93): an arc that stands upright, and the program of a
//! machine with an inverted axis. Each one must stay clean. Our own tests;
//! no outside source.

use camcraft_audit::sheet::audit;
use serde_json::{Value, json};

/// One pocket `P` with the 6 mm tool `T`, and the given stock box and zero.
fn project(moves: Value, stock: [f64; 3], zero: [f64; 3]) -> Value {
    json!({ "version": 98, "entities": [
        { "name": "P", "kind": "operation", "operation": { "order": 0, "tool": "T",
            "params": { "pocket": { "feed": 600.0, "plunge_feed": 300.0 } },
            "cache": { "moves": moves } } },
        { "name": "T", "kind": "tool", "tool": { "kind": "end_mill", "diameter": 6.0,
            "flute_len": 15.0, "feed": 600.0, "rpm": 9500.0, "flutes": 4, "number": 1 } },
        { "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "stock": { "box": { "dx": stock[0], "dy": stock[1], "dz": stock[2] } } },
        { "name": "G54", "kind": "wcs", "translation": zero } ] })
}

fn rules(d: &Value, nc: Option<&str>, sheet: Option<&str>) -> Vec<String> {
    audit(
        &d.to_string(),
        "p.camproj",
        nc.map(|t| (t, "p.nc")),
        sheet.map(|t| (t, "p.txt")),
    )
    .unwrap()
    .into_iter()
    .map(|f| f.rule_id)
    .collect()
}

const SHEET: &str = "SETUP SHEET - Implicit
STOCK
  box      X 100.000  Y 100.000  Z 10.000

WCS
  WCS (G54)  X 0.000  Y 0.000  Z 0.000   (entity G54)

OPERATIONS (program order)
   1  P            2D Pocket T              stock

TOOL LIST
  T              P                                  17.854      0.000    0.36     1
      D 6.000  flat end mill  FLUTE 15.000
  TOTAL: 1 tool(s), cut 17.854 mm, rapid 0.000 mm, 0.36
";

#[test]
fn an_upright_entry_arc_takes_the_time_the_sheet_says() {
    // A quarter of R5 down into the cut and 10 mm along it: 17.854 mm at 600
    // mm/min and one tool load, 0.36 minutes wherever the part sits.
    let slow = SHEET.replace("mm, 0.36", "mm, 0.87");
    for at in [-40.0, 40.0] {
        let xz = json!([
            { "kind": "feed", "from": [-5.0, at, 10.0], "to": [0.0, at, 5.0], "feed": 600.0,
              "arc": { "center": [0.0, 10.0], "ccw": false, "plane": "xz" } },
            { "kind": "feed", "from": [0.0, at, 5.0], "to": [10.0, at, 5.0], "feed": 600.0 } ]);
        let yz = json!([
            { "kind": "feed", "from": [at, -5.0, 10.0], "to": [at, 0.0, 5.0], "feed": 600.0,
              "arc": { "center": [0.0, 10.0], "ccw": true, "plane": "yz" } },
            { "kind": "feed", "from": [at, 0.0, 5.0], "to": [at, 10.0, 5.0], "feed": 600.0 } ]);
        for moves in [xz, yz] {
            let d = project(moves, [100.0, 100.0, 10.0], [0.0; 3]);
            assert!(rules(&d, None, Some(SHEET)).is_empty(), "at {at}");
            // The rule still judges such a path.
            assert_eq!(rules(&d, None, Some(&slow)), ["PRJ-DOC-05"], "at {at}");
        }
    }
}

/// The tool goes down beside the stock at X`x` and cuts into it to X`to`.
fn program(x: f64, to: f64) -> String {
    format!(
        "(OPERATION: P - POCKET)\nG21\nG90\nG00 X{x:.1} Y0. Z25.\nG00 Z5.\nG01 X{to:.1} F600.\nG00 Z25.\n"
    )
}

#[test]
fn the_program_of_a_machine_with_an_inverted_axis_is_not_read_as_the_part() {
    // The stock is X-60 to 60 and the zero at X-50. The tool goes down at part
    // X-65, so the program says X-15, and X15 for an inverted X.
    let plain = project(Value::Null, [120.0, 40.0, 10.0], [-50.0, 0.0, 0.0]);
    let (normal, inverted) = (program(-15.0, 30.0), program(15.0, -30.0));
    assert!(rules(&plain, Some(&normal), None).is_empty());
    // On a standard machine X15 is a rapid into solid stock.
    let axes = |direction: Value| {
        json!({ "path": "m", "machine": { "model": "M", "axes": [
            { "name": "X", "direction": direction }, { "name": "Y" }, { "name": "Z" } ] } })
    };
    let mut standard = plain.clone();
    standard["machine"] = axes(json!(1));
    for d in [&plain, &standard] {
        assert_eq!(rules(d, Some(&inverted), None), ["PRJ-NC-04"]);
    }
    let mut d = plain.clone();
    d["machine"] = axes(json!(-1));
    assert!(rules(&d, Some(&inverted), None).is_empty());
    // The setup's own machine is the one that runs the program.
    let mut d = plain;
    d["entities"].as_array_mut().unwrap().push(
        json!({ "name": "S1", "kind": "setup", "setup": { "stock": "Stock", "machine": axes(json!(-1)) } }),
    );
    assert!(rules(&d, Some(&inverted), None).is_empty());
}
