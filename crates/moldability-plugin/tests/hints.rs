//! The hints table of the panel and the `hints` of the `check` reply (CamCraftLabs#571), on the
//! boss part (a boss with a core hole) and the plate with a hole: each hint shows its rule and
//! source, fits the panel, and a click on it selects its faces.

use machinability_plugin::panel::WIDTH;
use machinability_plugin::report::Cell;
use moldability_plugin::report::{panel_declarations, parse_row};
use moldability_plugin::{check, select_params};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn read(path: &str) -> String {
    let p = format!("{}/../../data/mold/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The rows of one table: row key to (id, text).
fn table(cells: &[(String, Cell)], bind: &str) -> BTreeMap<usize, (String, String)> {
    let mut out: BTreeMap<usize, (String, String)> = BTreeMap::new();
    for (path, c) in cells {
        let mut it = path.trim_start_matches('/').split('/');
        if it.next() != Some(bind) {
            continue;
        }
        let k: usize = it.next().expect("key").parse().expect("number");
        let Cell::Text(t) = c else { panic!("{path}") };
        match it.next() {
            Some("id") => out.entry(k).or_default().0 = t.clone(),
            Some("text") => out.entry(k).or_default().1 = t.clone(),
            other => panic!("{path}: {other:?}"),
        }
    }
    out
}

#[test]
fn the_panel_lists_the_hints_with_their_rules_and_sources() {
    for (name, step) in [
        ("boss", "solidcraft/boss.step"),
        ("hole", "parts/hole.step"),
    ] {
        let bodies = ["Body".to_string()];
        let c = check(&read(step), &mold::Settings::default(), &bodies, &[]).expect("check");
        assert!(
            c.check.hints.iter().any(|h| h.rule_id == "MOLD-WELD"),
            "{name}: no weld-line hint"
        );
        let rows = table(&c.cells(), "hints");
        let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
        assert!(
            rows.values().all(|(_, t)| t.chars().count() <= WIDTH),
            "{name}: {text:?}"
        );
        let joined = text.join(" ");
        assert!(joined.contains("Weld-line hint"), "{name}: {joined}");
        assert!(joined.contains("Gate hint"), "{name}: {joined}");
        assert!(
            joined.contains("Rule MOLD-WELD, source:"),
            "{name}: {joined}"
        );
        assert!(joined.contains("Menges"), "{name}: {joined}");
        // The hints are numbered on from the findings, so a row id names one hint.
        let first = c.check.report.findings.len() + 1;
        let heads: Vec<&String> = rows
            .values()
            .filter(|(id, _)| id.matches('|').count() == 1)
            .map(|(_, t)| t)
            .collect();
        assert_eq!(heads.len(), c.check.hints.len(), "{name}: {heads:?}");
        assert!(heads[0].starts_with(&format!("{first}. ")), "{}", heads[0]);
        for (id, _) in rows.values() {
            let n: usize = id
                .split('|')
                .next()
                .and_then(|n| n.parse().ok())
                .expect("n");
            assert!(n >= first, "{id}");
            parse_row(id).expect("row parses");
        }
        // The summary counts the hints, and the reply has them with their source.
        let summary = table(&c.cells(), "rating");
        assert!(
            summary
                .values()
                .any(|(_, t)| t.contains("advice only: see Hints")),
            "{name}: {summary:?}"
        );
        let hints = c.reply["hints"].as_array().expect("hints");
        assert_eq!(hints.len(), c.check.hints.len());
        assert!(
            hints
                .iter()
                .all(|h| h["source"].as_str().is_some_and(|s| !s.is_empty()))
        );
    }
}

#[test]
fn a_click_on_a_hint_selects_its_faces() {
    // A `model.faces` reply made from the part itself, as SolidCraft lists a body's faces.
    let step = read("solidcraft/boss.step");
    let brep = machinability_web::step::read(&step).expect("step");
    let faces: Vec<Value> = brep
        .faces
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!({"index": i, "name": format!("Face{i}"), "surface_type": f.kind,
                   "area": f.area, "centroid": machinability_plugin::faces::centroid(f),
                   "plane_normal": f.normal})
        })
        .collect();
    let bodies = ["Box".to_string()];
    let c = check(
        &step,
        &mold::Settings::default(),
        &bodies,
        &[json!({ "faces": faces })],
    )
    .expect("check");
    let weld = c.reply["hints"]
        .as_array()
        .expect("hints")
        .iter()
        .find(|h| h["rule_id"] == "MOLD-WELD")
        .expect("weld")
        .clone();
    let names = weld["faces"].as_array().expect("faces");
    assert!(!names.is_empty());
    let sel = select_params(weld["row"].as_str().expect("row"), &bodies).expect("select");
    let items = sel["items"].as_array().expect("items");
    assert_eq!(items.len(), names.len());
    assert!(
        items
            .iter()
            .all(|i| i["body"] == "Box" && i["type"] == "face")
    );
}

#[test]
fn the_panel_has_a_hints_table_that_selects() {
    let d = panel_declarations();
    let nodes = d["panels"][0]["layout"]["nodes"].as_array().expect("nodes");
    let hints = nodes
        .iter()
        .find(|n| n["widget"]["table"]["bind"] == "/hints")
        .expect("hints table");
    assert_eq!(hints["widget"]["table"]["on_select"], "show");
}
