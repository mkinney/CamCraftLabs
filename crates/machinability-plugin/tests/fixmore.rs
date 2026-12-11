//! The hole and radius fixes in the plugin (CamCraftLabs#312), natively: which finding a call
//! names, the plan on the design SolidCraft exports, the Fillet feature check, the refusals and
//! the fix area of a clicked row. The same entries run through SolidCraft headless in CI (package-tests/
//! fix-*-demo.json, fix-*-without-click.json, sequence-tests/hole-*.json).

use machinability::Settings;
use machinability::holefix::{Action, DEEP, FLAT_BOTTOM, SIZE};
use machinability_plugin::fixmore::{self, Planned, Which};
use machinability_plugin::list;
use serde_json::{Value, json};

fn step(name: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn six() -> Settings {
    Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

fn before(name: &str) -> (machinability::brep::Brep, machinability::Analysis) {
    let b = machinability_web::step::read(&step(name)).expect("read");
    let a = machinability::analyze(name, &b, &six()).expect("analyze");
    (b, a)
}

#[test]
fn a_call_names_its_action_and_one_finding() {
    assert_eq!(
        fixmore::action(&json!({"action": "through"})),
        Ok(Action::Through)
    );
    assert!(fixmore::action(&json!({"action": "melt"})).is_err());
    assert!(fixmore::action(&json!({})).is_err());
    assert_eq!(fixmore::which(&json!({"finding": 2})), Ok(Which::Number(2)));
    assert_eq!(
        fixmore::which(&json!({"near": [1, 2.5, -3]})),
        Ok(Which::Near([1.0, 2.5, -3.0]))
    );
    assert_eq!(
        fixmore::which(&json!({"finding": 0, "near": [0, 0, 0]})),
        Ok(Which::Near([0.0; 3]))
    );
    assert!(fixmore::which(&json!({"finding": 1, "near": [0, 0, 0]})).is_err());
    assert!(fixmore::which(&json!({"near": [0, 0]})).is_err());
    assert!(fixmore::which(&json!({"finding": "one"})).is_err());
    assert!(fixmore::which(&json!({})).is_err());
}

#[test]
fn near_picks_the_finding_of_the_rule_on_the_hole_axis() {
    let (b, a) = before("deep_hole");
    let n = fixmore::number(&a, &b, &Which::Near([0.0, 0.0, 29.0]), &[FLAT_BOTTOM]).expect("near");
    assert_eq!(a.report.findings[n - 1].rule_id, FLAT_BOTTOM);
    let n = fixmore::number(&a, &b, &Which::Near([0.5, 0.0, 8.0]), &[DEEP]).expect("near");
    assert_eq!(a.report.findings[n - 1].rule_id, DEEP);
    let why = fixmore::number(&a, &b, &Which::Near([19.0, 19.0, 15.0]), &[FLAT_BOTTOM])
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("no MACH-HOLE-FLAT-BOTTOM finding within 10 mm"),
        "{why}"
    );
    assert_eq!(fixmore::number(&a, &b, &Which::Number(7), &[SIZE]), Ok(7));
}

#[test]
fn a_hole_fix_is_planned_and_the_unchanged_design_fails_its_check() {
    let (b, a) = before("deep_hole");
    let n = fixmore::number(&a, &b, &Which::Near([0.0, 0.0, 20.0]), &[DEEP]).expect("n");
    let Ok(Planned::Edit(e)) = fixmore::plan(&b, &a, n, Action::Shorten, &six()) else {
        panic!("no edit");
    };
    assert_eq!(e.commands.len(), 1);
    assert_eq!(e.commands[0]["command"], "solid.cylinder");
    // SolidCraft did nothing: the finding is still there, so the call must fail (and roll back).
    let why = fixmore::check(&e, &b, &a, &step("deep_hole"), &six())
        .err()
        .unwrap_or_default();
    assert!(why.contains("MACH-HOLE-DEEP"), "{why}");
    let reply = fixmore::refusal(Action::Shorten, Some(n), "a reason").0;
    assert_eq!(reply["applied"], false);
    assert_eq!(reply["why"], "a reason");
    let status = reply["status"].as_str().unwrap_or_default();
    assert!(
        status.starts_with("Shorten the hole not applied: a reason."),
        "{status}"
    );
    assert!(status.ends_with("The design is as it was."));
    // Another rule's row is refused with both rules named.
    let flat =
        fixmore::number(&a, &b, &Which::Near([0.0, 0.0, 20.0]), &[FLAT_BOTTOM]).expect("flat");
    let why = fixmore::plan(&b, &a, flat, Action::Shorten, &six())
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("is MACH-HOLE-FLAT-BOTTOM; this fix is for MACH-HOLE-DEEP only"),
        "{why}"
    );
}

#[test]
fn a_radius_grows_only_in_a_constant_fillet_feature() {
    let made = json!({"id": 17, "name": "Fillet1"});
    let fillet = json!({"id": 17, "name": "Fillet1", "type": "fillet", "type_name": "Fillet",
        "suppressed": false, "rolled_back": false, "definition": {"radius": "4", "edges": []}});
    assert_eq!(
        fixmore::fillet_feature(&made, &fillet),
        Ok((json!(17), "Fillet1".to_string()))
    );
    let why = fixmore::fillet_feature(&Value::Null, &Value::Null)
        .err()
        .unwrap_or_default();
    assert!(why.contains("does not say which feature"), "{why}");
    let extrude = json!({"name": "Slot", "type": "extrude", "type_name": "Extrude"});
    let why = fixmore::fillet_feature(&json!({"id": 5}), &extrude)
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("made by the Extrude feature \"Slot\", not by a Fillet feature"),
        "{why}"
    );
    let mut own = fillet.clone();
    own["definition"]["edge_radii"] = json!(["2", "3"]);
    assert!(fixmore::fillet_feature(&made, &own).is_err());
    let mut off = fillet.clone();
    off["suppressed"] = json!(true);
    assert!(fixmore::fillet_feature(&made, &off).is_err());
    assert_eq!(fixmore::failing(&json!({"recomputed": [3]})), None);
    assert!(fixmore::failing(&json!({"failing": [{"feature": 9, "error": "x"}]})).is_some());
    assert_eq!(fixmore::failing(&json!({"failing": []})), None);
}

#[test]
fn the_rating_lists_the_fixes_and_a_hint_for_each_row() {
    let text = step("deep_hole");
    let rated = machinability_plugin::rate(&text, &six(), &["Block".into()], &[]).expect("rate");
    let fixes = rated.reply["fixes"].as_array().expect("fixes");
    assert!(
        fixes
            .iter()
            .any(|f| f["action"] == "shorten" && f["ok"] == true),
        "{fixes:?}"
    );
    // No drill-point bottom: SolidCraft's cone cut does not read back (CamCraftLabs#355 review).
    assert!(
        fixes.iter().all(|f| f["action"] != "drill-point"),
        "{fixes:?}"
    );
    // The fix area of a clicked row says what each of its fixes would do (list::chosen).
    for (i, f) in rated.analysis.report.findings.iter().enumerate() {
        let row = rated.reply["findings"][i]["row"].as_str().expect("row");
        let area = list::chosen(&rated.model, Some(row)).join("\n");
        match f.rule_id.as_str() {
            FLAT_BOTTOM => {
                assert!(
                    area.starts_with(&format!("Finding {}: press a hole", i + 1)),
                    "{area}"
                );
                assert!(area.contains("Make it a through hole: not here"), "{area}");
                assert!(!area.contains("Drill-point"), "{area}");
            }
            DEEP => assert!(area.contains("Make it a through hole: not here"), "{area}"),
            _ => assert!(!area.is_empty()),
        }
    }
    assert!(
        rated
            .model
            .fixes
            .iter()
            .all(|f| !f.lines.is_empty() && f.lines.iter().all(|l| l.len() <= fixmore::LINE_BYTES))
    );
    // The panel keeps the fixes with the list (the work folder's JSON).
    let again: list::Model = serde_json::from_value(json!(rated.model)).expect("model round trip");
    assert_eq!(again.fixes, rated.model.fixes);
}

#[test]
fn a_rule_without_a_fix_shows_its_suggestions_in_the_fix_area() {
    let text = step("thin_wall");
    let rated = machinability_plugin::rate(&text, &six(), &["Block".into()], &[]).expect("rate");
    let i = rated
        .analysis
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == "MACH-THIN-WALL")
        .expect("thin wall");
    assert!(rated.model.fixes.iter().all(|f| f.finding != i + 1));
    let row = rated.reply["findings"][i]["row"].as_str().expect("row");
    let area = list::chosen(&rated.model, Some(row));
    assert!(
        area[0].ends_with("has no automatic fix. Suggested changes:"),
        "{area:?}"
    );
    assert!(area.len() > 1, "{area:?}");
}
