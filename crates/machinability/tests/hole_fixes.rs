//! MACH-HOLE-FLAT-BOTTOM fixes (CamCraftLabs#274): "use a flat-bottom drill" always, "make it a
//! through hole" only when the floor is thin and a drill would come out square on an outside
//! face; the same fixes in the CLI, the MCP answer and the page; each new fix cites its sources.

mod common;

use common::data;
use machinability::brep::{Brep, Face};
use machinability::cyl;
use machinability::geom::Mesh;
use machinability::mcp::handle;
use machinability::rules::{Rules, check_sources, hit_with, parse_rules, rules};
use machinability::through::exit;
use machinability::{Settings, analyze, page, reader};
use serde_json::{Value, json};

const RULE: &str = "MACH-HOLE-FLAT-BOTTOM";
const THROUGH: &str = "Make it a through hole, if nothing below needs the material.";
const DRILL: &str = "Use a flat-bottom drill: one tool and one operation give the flat bottom.";

fn deep_hole() -> Brep {
    reader::load(&data("parts/deep_hole.brep.json")).unwrap_or_else(|e| panic!("{e}"))
}

fn fixes(b: &Brep, s: &Settings) -> (Vec<String>, String) {
    let a = analyze("deep_hole", b, s).unwrap_or_else(|e| panic!("{e}"));
    let f = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == RULE)
        .unwrap_or_else(|| panic!("no {RULE}"));
    (
        f.suggestions.iter().map(|g| g.fix.clone()).collect(),
        f.why.text.clone(),
    )
}

/// The hole of `deep_hole` and its flat floor face.
fn hole_and_floor(b: &Brep) -> (cyl::CylGroup, usize) {
    let g = cyl::groups(b)
        .into_iter()
        .find(|g| g.is_hole())
        .unwrap_or_else(|| panic!("no hole"));
    let floor = b
        .faces
        .iter()
        .find(|f| {
            f.kind == "plane"
                && f.normal[2].abs() > 0.9999
                && (f.area - 4.0 * std::f64::consts::PI).abs() < 1.0
        })
        .map(|f| f.id)
        .unwrap_or_else(|| panic!("no floor"));
    (g, floor)
}

/// A square plane face of side 10 round (0, 0, z), its corners lifted by `tilt` on +X; added to
/// the part as an obstacle under the hole (a stand-in for another feature).
fn add_plate(b: &mut Brep, z: f64, tilt: f64) -> usize {
    let id = b.faces.len();
    let n = {
        let l = (1.0 + tilt * tilt / 100.0).sqrt();
        [-(tilt / 10.0) / l, 0.0, 1.0 / l]
    };
    b.faces.push(Face {
        tolerance: 0.0,
        id,
        kind: "plane".into(),
        area: 100.0,
        normal: n,
        origin: Some([0.0, 0.0, z]),
        axis: None,
        radius: None,
        concave: None,
        vertices: vec![
            [-5.0, -5.0, z - tilt / 2.0],
            [5.0, -5.0, z + tilt / 2.0],
            [5.0, 5.0, z + tilt / 2.0],
            [-5.0, 5.0, z - tilt / 2.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    });
    id
}

#[test]
fn deep_hole_comes_out_on_its_bottom_face_under_a_6_mm_floor() {
    let b = deep_hole();
    let (g, floor) = hole_and_floor(&b);
    let e = exit(&b, &Mesh::from_brep(&b), &g, floor).unwrap_or_else(|| panic!("no exit"));
    // make_parts.py: box from z 0 to 30, hole from z 6 up.
    assert!((e.floor - 6.0).abs() < 1e-3, "{e:?}");
    let f = &b.faces[e.face];
    assert!(f.normal[2] < -0.9999 && b.is_stock_face(f), "{f:?}");
}

#[test]
fn a_thin_floor_offers_both_new_fixes_and_says_why() {
    let (got, why) = fixes(&deep_hole(), &Settings::default());
    assert_eq!(
        got,
        vec![
            "Allow a drill-point (cone) bottom on the drawing.",
            "Keep the flat bottom: drill first and stop short, then make the bottom flat with an end mill that cuts to its centre.",
            DRILL,
            THROUGH
        ]
    );
    assert!(
        why.contains("under the floor is 6.0 mm (less than 3 x the diameter)"),
        "{why}"
    );
}

#[test]
fn a_floor_of_the_limit_or_more_leaves_the_through_hole_out() {
    // 6 mm under a D4 hole is 1.5 diameters: a limit below that leaves it out.
    for (ratio, through) in [(1.0, false), (1.4, false), (1.6, true)] {
        let s = Settings {
            max_through_floor_ratio: ratio,
            ..Settings::default()
        };
        let (got, why) = fixes(&deep_hole(), &s);
        assert_eq!(got.iter().any(|f| f == THROUGH), through, "ratio {ratio}");
        assert_eq!(
            why.contains("through hole"),
            through,
            "ratio {ratio}: {why}"
        );
        assert!(
            got.iter().any(|f| f == DRILL),
            "the drill is always offered"
        );
    }
}

#[test]
fn an_exit_on_another_feature_or_a_slant_leaves_the_through_hole_out() {
    // Another feature in the way: a plane square to the axis, inside the part (not on its box).
    let mut b = deep_hole();
    add_plate(&mut b, 3.0, 0.0);
    let (g, floor) = hole_and_floor(&b);
    assert_eq!(exit(&b, &Mesh::from_brep(&b), &g, floor), None);
    assert!(
        !fixes(&b, &Settings::default())
            .0
            .iter()
            .any(|f| f == THROUGH)
    );
    // A slanted face under the hole.
    let mut b = deep_hole();
    add_plate(&mut b, 3.0, 2.0);
    let (g, floor) = hole_and_floor(&b);
    assert_eq!(exit(&b, &Mesh::from_brep(&b), &g, floor), None);
    // Part of the rim comes out on another face: a small plate under one side only.
    let mut b = deep_hole();
    let id = add_plate(&mut b, 3.0, 0.0);
    for v in &mut b.faces[id].vertices {
        v[0] = v[0] / 5.0 * 0.5 + 1.0; // x from 0.5 to 1.5: under the rim, not under the axis
    }
    let (g, floor) = hole_and_floor(&b);
    assert_eq!(exit(&b, &Mesh::from_brep(&b), &g, floor), None);
}

#[test]
fn an_outside_exit_face_not_square_to_the_axis_leaves_the_through_hole_out() {
    // Only the squareness check differs: the exit face stays a stock face (normal along X, its
    // origin on the box's +X side), but it is no longer square to the hole's Z axis.
    let mut b = deep_hole();
    let (g, floor) = hole_and_floor(&b);
    let e = exit(&b, &Mesh::from_brep(&b), &g, floor).unwrap_or_else(|| panic!("no exit"));
    let hi_x = b.bbox().1[0];
    let f = &mut b.faces[e.face];
    f.normal = [1.0, 0.0, 0.0];
    if let Some(o) = f.origin.as_mut() {
        o[0] = hi_x;
    }
    assert!(b.is_stock_face(&b.faces[e.face]), "still a stock face");
    assert_eq!(exit(&b, &Mesh::from_brep(&b), &g, floor), None);
}

#[test]
fn no_face_below_means_no_exit() {
    let mut b = deep_hole();
    let (g, floor) = hole_and_floor(&b);
    for f in &mut b.faces {
        if f.kind == "plane" && f.normal[2] < -0.9999 {
            f.triangles.clear();
        }
    }
    assert_eq!(exit(&b, &Mesh::from_brep(&b), &g, floor), None);
}

#[test]
fn the_cli_prints_both_new_fixes() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", &data("parts/deep_hole.brep.json")])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains(DRILL) && text.contains(THROUGH), "{text}");
}

#[test]
fn the_mcp_answer_and_the_page_carry_both_new_fixes() {
    let path = data("parts/deep_hole.brep.json");
    let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"analyze_part","arguments":{"path": path}}});
    let r: Value = serde_json::from_str(&handle(&req.to_string()).unwrap_or_default())
        .unwrap_or_else(|e| panic!("{e}"));
    let text = r["result"]["content"][0]["text"].as_str().unwrap_or("");
    let a: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {r}"));
    let f = a["report"]["findings"]
        .as_array()
        .and_then(|v| v.iter().find(|f| f["rule_id"] == RULE))
        .unwrap_or_else(|| panic!("no {RULE}"));
    let got: Vec<&str> = f["suggestions"]
        .as_array()
        .map(|v| v.iter().filter_map(|g| g["fix"].as_str()).collect())
        .unwrap_or_default();
    assert!(got.contains(&DRILL) && got.contains(&THROUGH), "{got:?}");

    let b = deep_hole();
    let a = analyze("deep_hole", &b, &Settings::default()).unwrap_or_else(|e| panic!("{e}"));
    let p = page::html(&b, &a);
    for fix in [DRILL, THROUGH] {
        assert!(p.contains(&machinability::render::esc(fix)), "{fix}");
    }
}

#[test]
fn each_new_fix_cites_books_read_for_it() {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let rule = &r.rules[RULE];
    let cites = |fix: &str| {
        rule.suggestions
            .iter()
            .find(|g| g.fix == fix)
            .map(|g| g.cites.clone())
            .unwrap_or_else(|| panic!("no fix {fix}"))
    };
    assert_eq!(cites(THROUGH), vec!["Bralla", "Fitzpatrick"]);
    assert_eq!(
        cites(DRILL),
        vec!["Machinery's Handbook (29th", "Harvey Performance", "Bralla"]
    );
    // Each book a new fix cites has its printed page in the checked table.
    let doc = rule.document();
    assert!(
        doc.contains("Design for Manufacturability Handbook (2nd ed."),
        "{doc}"
    );
    assert!(doc.contains("pp. 4.49-4.50"), "{doc}");
    assert!(
        doc.contains("Machining and CNC Technology (3rd ed."),
        "{doc}"
    );
    assert!(doc.contains("p. 279"), "{doc}");
    assert!(check_sources(&r).is_empty());
}

fn table(suggestions: &str) -> Rules {
    let json = format!(
        r#"{{ "weights": {{ "will_fail": 25, "costly": 8, "note": 2, "repeat_factor": 0.25, "repeat_cap": 2.0, "impossible_score_cap": 39 }},
        "rules": {{ "R": {{ "severity": "note", "title": "t", "why": "w",
        "source": "Bralla, Handbook: holes; Fitzpatrick, Machining: drilling; Fitz, Other: x", "source_checked": true,
        "pages": ["4.49", "279", "1"], "suggestions": {suggestions} }} }} }}"#
    );
    parse_rules(&json).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_source_check_refuses_a_cite_that_names_no_source_or_two() {
    let ok = table(r#"[{ "fix": "a", "trade_off": "b", "cites": ["Bralla", "Fitzpatrick"] }]"#);
    assert!(check_sources(&ok).is_empty(), "{:?}", check_sources(&ok));
    let none = table(r#"[{ "fix": "a", "trade_off": "b", "cites": ["Smith"] }]"#);
    let p = check_sources(&none);
    assert!(p.len() == 1 && p[0].contains("names 0"), "{p:?}");
    let two = table(r#"[{ "fix": "a", "trade_off": "b", "cites": ["Fitz"] }]"#);
    let p = check_sources(&two);
    assert!(p.len() == 1 && p[0].contains("names 2"), "{p:?}");
    let empty = table(r#"[{ "fix": "a", "trade_off": "b", "cites": [""] }]"#);
    assert!(check_sources(&empty)[0].contains("names 0"));
}

#[test]
fn a_fix_waits_for_a_known_condition_and_shows_only_when_it_is_met() {
    let bad = table(r#"[{ "fix": "a", "trade_off": "b", "when": "someday" }]"#);
    let p = check_sources(&bad);
    assert!(
        p.len() == 1 && p[0].contains("unknown condition 'someday'"),
        "{p:?}"
    );

    let r = table(
        r#"[{ "fix": "always", "trade_off": "b" }, { "fix": "through", "trade_off": "c", "when": "through_hole" }]"#,
    );
    assert!(check_sources(&r).is_empty());
    let spec = || machinability::rules::HitSpec {
        rule: "R",
        severity: None,
        what: "w".into(),
        detail: "d".into(),
        measure: None,
        extra: String::new(),
        faces: vec![],
        at: [0.0; 3],
    };
    let fixes = |met: &[&str]| -> Vec<String> {
        hit_with(&r, spec(), met)
            .finding
            .suggestions
            .into_iter()
            .map(|g| g.fix)
            .collect()
    };
    assert_eq!(fixes(&[]), vec!["always"]);
    assert_eq!(fixes(&["through_hole"]), vec!["always", "through"]);
    assert_eq!(
        machinability::rules::hit(&r, spec())
            .finding
            .suggestions
            .len(),
        1,
        "hit offers no conditional fix"
    );
}

#[test]
fn an_own_rule_fix_with_an_unknown_condition_is_refused() {
    // The fix check runs before the own-rule branch, so a typo in `when` cannot hide a fix.
    let json = r#"{ "weights": { "will_fail": 25, "costly": 8, "note": 2, "repeat_factor": 0.25, "repeat_cap": 2.0, "impossible_score_cap": 39 },
        "rules": { "R": { "severity": "note", "title": "t", "why": "w",
        "source": "Own rule: the part must fit", "source_checked": true,
        "suggestions": [{ "fix": "a", "trade_off": "b", "when": "someday" }] } } }"#;
    let r = parse_rules(json).unwrap_or_else(|e| panic!("{e}"));
    let p = check_sources(&r);
    assert!(
        p.len() == 1 && p[0].contains("unknown condition 'someday'"),
        "{p:?}"
    );
}

#[test]
fn old_settings_without_the_new_field_still_read() {
    let mut v = serde_json::to_value(Settings::default()).unwrap_or_else(|e| panic!("{e}"));
    if let Some(o) = v.as_object_mut() {
        o.remove("max_through_floor_ratio");
    }
    let s: Settings = serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.max_through_floor_ratio, 3.0);
}
