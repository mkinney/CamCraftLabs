//! The tips in the tab All and the `hints` of the `check` reply (CamCraftLabs#571, #1415), on the
//! boss part (a boss with a core hole) and the plate with a hole: each hint shows its rule and
//! source, fits the panel, and a click on it selects its faces.

use machinability_plugin::panel::WIDTH;
use moldability_plugin::report::{NONE_ROW, parse_row};
use moldability_plugin::{check, select_params};
use serde_json::{Value, json};

mod table;
use table::{all_shown, table};

fn read(path: &str) -> String {
    let p = format!("{}/../../data/mold/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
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
        let first = c.check.report.findings.len() + 1;
        let details = table(&all_shown(&c.panel), "findings");
        let number = |id: &str| id.split('|').next().and_then(|n| n.parse::<usize>().ok());
        let mut rows = details.clone();
        rows.retain(|_, (id, _)| number(id).is_some_and(|n| n >= first));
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
        let heads: Vec<&String> = rows
            .values()
            .filter(|(id, _)| id.matches('|').count() == 1)
            .map(|(_, t)| t)
            .collect();
        assert_eq!(heads.len(), c.check.hints.len(), "{name}: {heads:?}");
        assert!(heads[0].starts_with(&format!("{first}. ")), "{}", heads[0]);
        for (id, _) in rows.values() {
            parse_row(id).expect("row parses");
        }
        // The summary counts the hints, and the reply has them with their source.
        let sentences = details.values().filter(|(id, _)| id == NONE_ROW);
        let sentences: Vec<&str> = sentences.map(|(_, t)| t.as_str()).collect();
        assert!(
            sentences.join(" ").contains("advice only: see the table."),
            "{name}: {sentences:?}"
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
