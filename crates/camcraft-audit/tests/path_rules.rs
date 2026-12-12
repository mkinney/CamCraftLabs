//! The limits of the CamCraftLabs#93 rules: for each one, the near case that
//! must stay clean beside the fault that must be reported. The seeded fault
//! of every rule, with all the fields of the form, is in `every_rule.rs`.

use camcraft_audit::sheet::audit;
use serde_json::{Value, json};

/// Each half of the quaternion of a quarter turn about Z.
const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

fn mv(kind: &str, from: [f64; 3], to: [f64; 3]) -> Value {
    json!({ "kind": kind, "from": from, "to": to, "feed": 600.0 })
}

/// A 40 x 40 x 10 stock (X and Y from -20 to 20, Z from 0 to 10).
fn stock() -> Value {
    json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 40.0, "dy": 40.0, "dz": 10.0 } } })
}

fn tool(name: &str, number: i64, kind: &str) -> Value {
    json!({ "name": name, "kind": "tool", "tool": { "kind": kind, "diameter": 6.0, "corner_r": 0.0,
        "flute_len": 15.0, "shank_len": 10.0, "holder_d": 40.0, "holder_len": 30.0, "feed": 600.0,
        "rpm": 9500.0, "flutes": 4, "number": number } })
}

fn pocket(name: &str, order: i64, moves: Vec<Value>) -> Value {
    json!({ "name": name, "kind": "operation", "operation": { "order": order, "tool": "T",
        "params": { "pocket": { "feed": 600.0, "plunge_feed": 300.0 } }, "cache": { "moves": moves } } })
}

fn hole(name: &str, order: i64, kind: &str, bottom: f64) -> Value {
    json!({ "name": name, "kind": "operation", "operation": { "order": order, "tool": "T",
        "params": { "drill": { "feed": 100.0 } }, "cache": {
            "moves": [mv("plunge", [0.0, 0.0, 10.0], [0.0, 0.0, bottom])],
            "cycles": [{ "kind": kind, "xy": [0.0, 0.0], "entry_z": 10.0, "bottom_z": bottom, "dwell": 0.0 }] } } })
}

fn setup(name: &str) -> Value {
    json!({ "name": name, "kind": "setup", "setup": { "stock": "Stock" } })
}

fn doc(mut entities: Vec<Value>) -> Value {
    entities.push(stock());
    json!({ "version": 98, "entities": entities })
}

fn rules(d: &Value) -> Vec<String> {
    with(d, None, None).unwrap()
}

fn with(d: &Value, nc: Option<&str>, sheet: Option<&str>) -> Result<Vec<String>, String> {
    let found = audit(
        &d.to_string(),
        "p.camproj",
        nc.map(|t| (t, "p.nc")),
        sheet.map(|t| (t, "p.txt")),
    )?;
    Ok(found.into_iter().map(|f| f.rule_id).collect())
}

fn none() -> Vec<String> {
    Vec::new()
}

/// Down to Z5 at X0 Y0, then along X to 10.
fn cut() -> Vec<Value> {
    vec![
        mv("plunge", [0.0, 0.0, 12.0], [0.0, 0.0, 5.0]),
        mv("feed", [0.0, 0.0, 5.0], [10.0, 0.0, 5.0]),
    ]
}

#[test]
fn a_hole_is_judged_against_the_stick_out_the_project_states() {
    // 15 of flutes and 10 of shank: 25 is reached, 25.5 is not.
    let t = tool("T", 1, "drill");
    assert_eq!(
        rules(&doc(vec![hole("H", 0, "drill", -15.0), t.clone()])),
        none()
    );
    let deep = hole("H", 0, "drill", -15.5);
    assert_eq!(rules(&doc(vec![deep.clone(), t.clone()])), ["PRJ-TOOL-07"]);
    // A library holder states its own projection.
    let mut long = t.clone();
    long["tool"]["holder"] = json!({ "entry": "BT30 ER20", "gauge_len": 60.0, "projection": 30.0 });
    assert_eq!(rules(&doc(vec![deep.clone(), long])), none());
    // A drawn body, a tool with no holder wider than itself: not known.
    let mut drawn = t.clone();
    drawn["tool"]["body"] = json!({ "source": "x" });
    assert_eq!(rules(&doc(vec![deep.clone(), drawn])), none());
    for key in ["holder_d", "holder_len"] {
        let mut bare = t.clone();
        bare["tool"][key] = json!(0.0);
        assert_eq!(rules(&doc(vec![deep.clone(), bare])), none(), "{key}");
    }
}

#[test]
fn only_a_blind_straight_plunge_into_solid_stock_is_reported() {
    let mut blind = tool("T", 1, "end_mill");
    blind["tool"]["center_cutting"] = json!(false);
    let p = |moves| doc(vec![pocket("P", 0, moves), blind.clone()]);
    assert_eq!(rules(&p(cut())), ["PRJ-OPS-06"]);
    // To the bottom of the stock and through it, in the stock and beside it.
    let down = |x: f64, z: f64| p(vec![mv("plunge", [x, 0.0, 12.0], [x, 0.0, z])]);
    for z in [0.0, -1.0] {
        assert_eq!(rules(&down(0.0, z)), ["PRJ-OPS-06"], "to Z{z}");
        assert_eq!(rules(&down(30.0, z)), none(), "to Z{z}");
    }
    // A ramp down, and a plunge beside the stock, need no centre edge.
    assert_eq!(
        rules(&p(vec![mv("plunge", [0.0, 0.0, 12.0], [9.0, 0.0, 5.0])])),
        none()
    );
    assert_eq!(
        rules(&p(vec![mv("plunge", [30.0, 0.0, 12.0], [30.0, 0.0, 5.0])])),
        none()
    );
    // An entry hole drilled before it.
    let mut d = doc(vec![
        hole("H", 0, "drill", 0.0),
        pocket("P", 1, cut()),
        tool("T", 1, "drill"),
    ]);
    blind["name"] = json!("B");
    blind["tool"]["number"] = json!(2);
    d["entities"][1]["operation"]["tool"] = json!("B");
    d["entities"].as_array_mut().unwrap().push(blind);
    assert_eq!(rules(&d), none());
    d["entities"][1]["operation"]["cache"]["moves"][0]["to"][2] = json!(-1.0);
    assert_eq!(rules(&d), none(), "through the drilled hole");
    // The same drill, not generated: what it opened is not known.
    d["entities"][0]["operation"]["cache"] = Value::Null;
    assert_eq!(rules(&d), none());
}

#[test]
fn the_same_cut_twice_needs_one_definition_and_one_setup() {
    let twin = |name: &str, order| {
        let mut o = pocket(name, order, cut());
        o["operation"]["src"] = json!("stock");
        o
    };
    let t = tool("T", 1, "end_mill");
    let mut d = doc(vec![twin("A", 0), twin("B", 1), t]);
    assert_eq!(rules(&d), ["PRJ-OPS-07"]);
    let mut other = d.clone();
    other["entities"][1]["operation"]["params"]["pocket"]["stepdown"] = json!(1.0);
    assert_eq!(rules(&other), none());
    let mut area = d.clone();
    area["entities"][1]["operation"]["area"] = json!({ "do_not_touch": [] });
    assert_eq!(rules(&area), none());
    // Two setups cut two sides of the part.
    d["entities"]
        .as_array_mut()
        .unwrap()
        .extend([setup("S1"), setup("S2")]);
    d["entities"][0]["operation"]["setup"] = json!("S1");
    d["entities"][1]["operation"]["setup"] = json!("S2");
    assert_eq!(rules(&d), none());
    d["entities"][1]["operation"]["setup"] = json!("S1");
    assert_eq!(rules(&d), ["PRJ-OPS-07"]);
}

#[test]
fn holes_are_spotted_then_drilled_then_tapped() {
    let t = || tool("T", 1, "drill");
    let right = vec![
        hole("Spot", 0, "spot", 8.0),
        hole("Drill", 1, "peck", 0.0),
        hole("Tap", 2, "tap", 2.0),
        t(),
    ];
    assert_eq!(rules(&doc(right)), none());
    let tap_first = vec![
        hole("Tap", 0, "tap", 2.0),
        hole("Drill", 1, "peck", 0.0),
        t(),
    ];
    assert_eq!(rules(&doc(tap_first)), ["PRJ-OPS-08"]);
    let spot_last = vec![
        hole("Drill", 0, "deep", 0.0),
        hole("Spot", 1, "spot", 8.0),
        t(),
    ];
    assert_eq!(rules(&doc(spot_last)), ["PRJ-OPS-08"]);
    // A drill, a tap, and a later drill in the same place (a counter-drill):
    // the hole was there for the tap.
    let after = vec![
        hole("Pilot", 0, "drill", 0.0),
        hole("Tap", 1, "tap", 2.0),
        hole("Counter", 2, "drill", 7.0),
        t(),
    ];
    assert_eq!(rules(&doc(after)), none());
    // Another hole.
    let mut d = doc(vec![
        hole("Tap", 0, "tap", 2.0),
        hole("Drill", 1, "drill", 0.0),
        t(),
    ]);
    d["entities"][1]["operation"]["cache"]["cycles"][0]["xy"] = json!([9.0, 0.0]);
    assert_eq!(rules(&d), none());
}

/// A jaw 4 mm wide from X13 on, 8 mm high, modelled about its own origin.
fn jaw(x: f64) -> Value {
    let (lo, hi) = ([0.0, -10.0, 8.0], [4.0, 10.0, 8.0]);
    json!({ "name": "Jaw", "translation": [x, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0],
        "fixture": { "setup": "S1" }, "facets": [
            [lo, [hi[0], lo[1], 8.0], hi], [lo, hi, [lo[0], hi[1], 8.0]] ] })
}

#[test]
fn a_tool_is_kept_out_of_the_fixture_by_its_radius() {
    let d = |j: Value| {
        doc(vec![
            pocket("P", 0, cut()),
            tool("T", 1, "end_mill"),
            setup("S1"),
            j,
        ])
    };
    // The cut ends at X10 with a 3 mm radius: a jaw from X13.1 on is clear, one
    // from X12 on is cut by the edge, one from X9 on by the centre.
    assert_eq!(rules(&d(jaw(13.1))), none());
    assert_eq!(rules(&d(jaw(12.0))), ["PRJ-SET-07"]);
    assert_eq!(rules(&d(jaw(9.0))), ["PRJ-SET-07"]);
    // Only a flat end mill fills its radius at the tip: a ball is judged by
    // its axis.
    let mut ball = d(jaw(12.0));
    ball["entities"][1]["tool"]["kind"] = json!("ball_nose");
    assert_eq!(rules(&ball), none());
    // The jaw turned a half turn about Z stands on the other side.
    let mut turned = jaw(14.0);
    turned["rotation"] = json!([0.0, 0.0, 1.0, 0.0]);
    assert_eq!(rules(&d(turned)), ["PRJ-SET-07"], "from X10 to X14");
    // Below the cut, and in the way of another setup only.
    let mut low = jaw(9.0);
    low["translation"] = json!([9.0, 0.0, -3.0]);
    assert_eq!(rules(&d(low)), none());
    let mut two = d(jaw(9.0));
    two["entities"].as_array_mut().unwrap().push(setup("S2"));
    two["entities"][0]["operation"]["setup"] = json!("S2");
    assert_eq!(rules(&two), none());
    two["entities"][0]["operation"]["setup"] = json!("S1");
    assert_eq!(rules(&two), ["PRJ-SET-07"]);
}

#[test]
fn a_way_longer_than_the_stroke_is_reported_and_a_shorter_one_is_not() {
    let mut d = doc(vec![pocket("P", 0, cut()), tool("T", 1, "end_mill")]);
    d["machine"] = json!({ "path": "x", "machine": { "model": "M",
        "axes": [{ "name": "X", "travel": [-300.0, -290.0] }, { "name": "A", "travel": null }] } });
    // The way is 10 mm and so is the stroke; where the stroke lies is the
    // machine's own frame, which the project does not connect to the part.
    assert_eq!(rules(&d), none());
    d["machine"]["machine"]["axes"][0]["travel"] = json!([-300.0, -291.0]);
    assert_eq!(rules(&d), ["PRJ-SET-08"]);
    // A turned work offset runs the part's X along another axis.
    let mut turned = d.clone();
    turned["entities"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "name": "W", "kind": "wcs",
        "translation": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, HALF, HALF] }));
    assert_eq!(rules(&turned), none());
    // A setup with its own machine does not run on the project's.
    let mut own = d;
    let mut s = setup("S1");
    s["setup"]["machine"] = json!({ "path": "y" });
    own["entities"].as_array_mut().unwrap().push(s);
    assert_eq!(rules(&own), none());
}

#[test]
fn the_post_is_compared_only_when_both_sides_name_one() {
    let base = doc(vec![pocket("P", 0, cut()), tool("T", 1, "end_mill")]);
    let mut d = base.clone();
    d["machine"] = json!({ "path": "x", "machine": { "model": "M", "post": "Haas" } });
    assert_eq!(rules(&d), none(), "no post stated: CamCraft's default");
    d["post"] = json!({ "named": "Haas" });
    assert_eq!(rules(&d), none());
    d["post"] = json!({ "file": "mine.cps" });
    assert_eq!(rules(&d), none());
    d["post"] = json!({ "named": "Mach4" });
    assert_eq!(rules(&d), ["PRJ-SET-09"]);
    let mut s = setup("S1");
    s["setup"]["post"] = json!({ "named": "Haas" });
    d["entities"].as_array_mut().unwrap().push(s);
    assert_eq!(rules(&d), none(), "the setup posts with its own");
}

#[test]
fn a_suppressed_operation_is_not_missing_from_the_program() {
    let mut d = doc(vec![
        pocket("P", 0, cut()),
        pocket("Q", 1, cut()),
        tool("T", 1, "end_mill"),
    ]);
    let nc = "(OPERATION: P - POCKET)\nG21\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG01 X10.\nG00 Z25.\n";
    assert_eq!(with(&d, Some(nc), None).unwrap(), ["PRJ-NC-01"]);
    d["entities"][1]["operation"]["suppressed"] = json!(true);
    assert_eq!(with(&d, Some(nc), None).unwrap(), none());
}

#[test]
fn a_3d_finish_links_at_its_own_height() {
    // The hop stops at Z12, under the clearance height: a 3D finish links its
    // passes just above the stock it has certified, a pocket does not.
    let nc = "(OPERATION: P - X)\nG21\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG01 X10.\nG00 Z12.\nG00 X0.\nG01 Z5.\nG00 Z25.\n";
    let mut d = doc(vec![pocket("P", 0, cut()), tool("T", 1, "end_mill")]);
    let clearance = json!({ "reference": "fixed", "offset": 25.0 });
    d["entities"][0]["operation"]["params"]["pocket"]["clearance_z"] = clearance.clone();
    assert_eq!(with(&d, Some(nc), None).unwrap(), ["PRJ-NC-03"]);
    d["entities"][0]["operation"]["params"] =
        json!({ "finish3d": { "feed": 600.0, "clearance_z": clearance } });
    assert_eq!(with(&d, Some(nc), None).unwrap(), none());
}

/// The sheet of one pocket `P` with the tool `T`: 17 mm at 600 mm/min and one
/// tool load, in the layout of a sheet that CamCraft main `f35e20fa` exported
/// (the TYPE column is not padded there).
const SHEET: &str = "SETUP SHEET - Implicit
LAW: every number is resolved from the live document at render
     time (no timestamps - the same document renders byte-identical).
PAGE 1 OF 1 (single-page sheet)

STOCK
  entity   Stock
  box      X 40.000  Y 40.000  Z 10.000
  placed at  X 0.000  Y 0.000  Z 0.000

WCS
  WCS (G54)  X 0.000  Y 0.000  Z 10.000   (entity G54)
  origin: top of stock, centre - the program's zero point

OPERATIONS (program order)
   #  NAME         TYPE       TOOL           SOURCE            CLR      RET      TOP      BOT
   1  P            2D Pocket T              stock          25.000        -   10.000    5.000
      Floor stock +0.500 mm

TOOL LIST
  TOOL           OPERATIONS                         CUT mm   RAPID mm     MIN   CHG
  T              P                                  17.000      0.000    0.36     1
      D 6.000  flat end mill  FLUTE 15.000
  TOTAL: 1 tool(s), cut 17.000 mm, rapid 0.000 mm, 0.36


END OF SHEET
";

#[test]
fn the_setup_sheet_is_compared_with_the_project() {
    let wcs = json!({ "name": "G54", "kind": "wcs", "translation": [0.0, 0.0, 10.0] });
    let d = doc(vec![pocket("P", 0, cut()), tool("T", 1, "end_mill"), wcs]);
    let sheet = |from: &str, to: &str| {
        assert!(SHEET.contains(from), "{from}");
        with(&d, None, Some(&SHEET.replace(from, to))).unwrap()
    };
    assert_eq!(sheet("2D Pocket", "2D Pocket"), none());
    // Each thing the operator takes from the sheet.
    for (from, to) in [
        ("   1  P   ", "   1  Old "),
        ("2D Pocket T   ", "2D Pocket U   "),
        ("  T              P", "  U              P"),
        ("D 6.000", "D 8.000"),
        ("FLUTE 15.000", "FLUTE 22.000"),
        ("Z 10.000\n  placed", "Z 12.000\n  placed"),
        ("Z 10.000   (entity", "Z 0.000   (entity"),
    ] {
        assert_eq!(sheet(from, to), ["PRJ-DOC-04"], "{from} -> {to}");
    }
    let extra = "      Floor stock +0.500 mm\n   2  Q            2D Pocket T              stock\n";
    assert_eq!(
        sheet("      Floor stock +0.500 mm\n", extra),
        ["PRJ-DOC-04"]
    );
    assert_eq!(sheet("mm, 0.36", "mm, 0.40"), ["PRJ-DOC-05"]);
    // A path that is not cached as text gives no time to compare.
    let mut packed = d.clone();
    packed["entities"][0]["operation"]["cache"] = Value::Null;
    packed["entities"][0]["operation"]["cache_gz"] = json!("H4sI");
    let slow = SHEET.replace("mm, 0.36", "mm, 0.40");
    assert_eq!(with(&packed, None, Some(&slow)).unwrap(), none());
    // Another text file is an error, not a clean sheet.
    let e = with(&d, None, Some("shopping list\n")).unwrap_err();
    assert!(
        e.contains("p.txt") && e.contains("not a CamCraft setup sheet"),
        "{e}"
    );
}
