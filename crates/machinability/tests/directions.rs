//! The tool direction choices of CamCraftLabs#261: top only by default (CLI, MCP and library),
//! the six sides, 4-axis indexing and 3+2, with the setups named in plain words.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::mcp::handle;
use machinability::settings::{Rotary, four_axis, label, parse_directions, setups_text};
use machinability::{Analysis, Settings, analyze, analyze_file};
use serde_json::{Value, json};

/// A 60 x 40 x 30 block with one R4-cornered pocket on the top, one on the front (-Y) and one on
/// the right side (+X) (tools/step-reader/make_parts.py).
const PART: &str = "parts/three_setups.brep.json";

fn run(directions: &str) -> (Brep, Analysis) {
    let b = machinability::reader::load(&data(PART)).expect("load");
    let s = Settings {
        directions: parse_directions(directions).expect("directions"),
        ..Settings::default()
    };
    let a = analyze(PART, &b, &s).expect("analyze");
    (b, a)
}

/// Does an undercut finding mark the floor of the pocket that opens towards `n`? The floor is the
/// largest face with that outward normal that is not on the stock block (the walls of the other
/// pockets can face the same way, but they are smaller).
fn undercut_on(b: &Brep, a: &Analysis, n: [f64; 3]) -> bool {
    let floor = b
        .faces
        .iter()
        .filter(|f| !b.is_stock_face(f))
        .filter(|f| (0..3).all(|k| (f.normal[k] - n[k]).abs() < 1e-6))
        .max_by(|x, y| x.area.total_cmp(&y.area))
        .expect("a pocket floor")
        .id;
    a.marks
        .iter()
        .filter(|m| m.rule_id == "MACH-UNDERCUT")
        .any(|m| m.faces.contains(&floor))
}

const FRONT: [f64; 3] = [0.0, -1.0, 0.0];
const RIGHT: [f64; 3] = [1.0, 0.0, 0.0];

#[test]
fn the_default_is_top_only() {
    assert_eq!(Settings::default().directions, vec![[0.0, 0.0, 1.0]]);
    for name in ["", "default", "top", "3axis"] {
        assert_eq!(
            parse_directions(name).expect("top"),
            vec![[0.0, 0.0, 1.0]],
            "{name:?}"
        );
    }
    let a = analyze_file(&data(PART), &Settings::default()).expect("analyze");
    assert_eq!(a.setup_directions, ["top"]);
    assert_eq!(a.setups_text, "1 setup: top");
}

#[test]
fn the_choices_have_their_directions() {
    assert_eq!(parse_directions("6").expect("6").len(), 6);
    assert_eq!(parse_directions("flip").expect("flip").len(), 6);
    assert_eq!(parse_directions("3+2").expect("3+2").len(), 18);
    // 4-axis: 8 positions at 45 degrees around the rotary axis, plus its 2 ends on a re-clamp.
    let a = parse_directions("4axis").expect("4axis");
    assert_eq!(a, four_axis(Rotary::A, false));
    assert_eq!(a.len(), 8);
    assert!(a.iter().all(|d| d[0] == 0.0), "A turns around X: {a:?}");
    let names: Vec<String> = a.iter().map(|d| label(*d)).collect();
    assert_eq!(
        names,
        [
            "top",
            "top-front",
            "front",
            "bottom-front",
            "bottom",
            "bottom-back",
            "back",
            "top-back"
        ]
    );
    let b = parse_directions("4axis-b").expect("4axis-b");
    assert!(b.iter().all(|d| d[1] == 0.0), "B turns around Y: {b:?}");
    let ends = parse_directions("4axis-reclamp").expect("reclamp");
    assert_eq!(ends.len(), 10);
    assert!(ends.contains(&[1.0, 0.0, 0.0]) && ends.contains(&[-1.0, 0.0, 0.0]));
    let ends_b = parse_directions("4axis-b-reclamp").expect("reclamp b");
    assert!(ends_b.contains(&[0.0, 1.0, 0.0]) && ends_b.contains(&[0.0, -1.0, 0.0]));
    for d in a.iter().chain(&b).chain(&ends) {
        let len: f64 = d.iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!((len - 1.0).abs() < 1e-12, "{d:?}");
    }
    assert!(parse_directions("4axis-c").is_err());
}

#[test]
fn the_sides_have_plain_names() {
    for (d, want) in [
        ([0.0, 0.0, 1.0], "top"),
        ([0.0, 0.0, -1.0], "bottom"),
        ([0.0, -1.0, 0.0], "front"),
        ([0.0, 1.0, 0.0], "back"),
        ([1.0, 0.0, 0.0], "right"),
        ([-1.0, 0.0, 0.0], "left"),
    ] {
        assert_eq!(label(d), want);
    }
    let names: Vec<String> = parse_directions("3+2")
        .expect("3+2")
        .iter()
        .map(|d| label(*d))
        .collect();
    assert!(names.contains(&"top-right".to_string()), "{names:?}");
    assert!(names.contains(&"back-left".to_string()), "{names:?}");
    assert!(names.iter().all(|n| !n.starts_with('(')), "{names:?}");
    assert_eq!(label([0.6, 0.0, 0.8]), "(0.60, 0.00, 0.80)");
    assert_eq!(
        setups_text(&["top".into(), "bottom".into()]),
        "2 setups: top, bottom"
    );
}

#[test]
fn top_only_does_not_reach_the_side_pockets() {
    let (b, a) = run("top");
    assert_eq!(a.setups, Some(1));
    assert!(undercut_on(&b, &a, FRONT) && undercut_on(&b, &a, RIGHT));
}

#[test]
fn four_axis_reaches_the_front_pocket_but_not_the_x_end() {
    let (b, a) = run("4axis");
    assert_eq!(a.setup_directions, ["top", "front"]);
    assert_eq!(a.setups_text, "2 setups: top, front");
    assert!(!undercut_on(&b, &a, FRONT), "the rotary turns the front up");
    assert!(undercut_on(&b, &a, RIGHT), "the +X end needs a re-clamp");
    // With a re-clamp the end is reached too, and nothing is out of reach.
    let (_, a) = run("4axis-reclamp");
    assert_eq!(a.setups, Some(3), "{:?}", a.setup_directions);
    assert!(
        a.report
            .findings
            .iter()
            .all(|f| f.rule_id != "MACH-UNDERCUT")
    );
    // B around Y: the right side is a rotary position, the front is an end.
    let (b, a) = run("4axis-b");
    assert!(undercut_on(&b, &a, FRONT) && !undercut_on(&b, &a, RIGHT));
    assert_eq!(a.setup_directions, ["top", "right"]);
}

#[test]
fn the_setups_finding_names_the_sides() {
    let (_, a) = run("6");
    let f = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MACH-SETUPS")
        .expect("MACH-SETUPS");
    assert!(f.what.contains("3 setups: top, "), "{}", f.what);
    assert!(a.setups_text.starts_with("3 setups: "), "{}", a.setups_text);
}

#[test]
fn the_cli_defaults_to_top_only() {
    let exe = env!("CARGO_BIN_EXE_machinability");
    let out = |args: &[&str]| {
        let o = std::process::Command::new(exe)
            .arg("analyze")
            .arg(data(PART))
            .args(args)
            .output()
            .expect("run");
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let top = out(&[]);
    // The second line of the text report (CamCraftLabs#282) names the setups and their sides.
    assert!(top.contains("\n1 setup (from top) | "), "{top}");
    assert!(top.contains(" UNDERCUT "), "{top}");
    let four = out(&["--directions", "4axis"]);
    assert!(four.contains("\n2 setups (from top, front) | "), "{four}");
}

fn mcp(arguments: Value) -> Value {
    let r: Value = serde_json::from_str(
        &handle(
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
                "params":{"name":"analyze_part","arguments": arguments}})
            .to_string(),
        )
        .expect("a reply"),
    )
    .expect("json");
    assert_eq!(r["result"]["isError"], false, "{r}");
    serde_json::from_str(r["result"]["content"][0]["text"].as_str().expect("text")).expect("json")
}

#[test]
fn mcp_defaults_to_top_only() {
    let a = mcp(json!({"path": data(PART)}));
    assert_eq!(a["setup_directions"], json!(["top"]));
    assert_eq!(a["setups_text"], "1 setup: top");
    let a = mcp(json!({"path": data(PART), "directions": "4axis"}));
    assert_eq!(a["setups_text"], "2 setups: top, front");
    let list =
        handle(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}).to_string()).expect("list");
    assert!(list.contains("\\\"top\\\" (default"), "{list}");
    assert!(list.contains("Simultaneous 5-axis is not rated"), "{list}");
}
