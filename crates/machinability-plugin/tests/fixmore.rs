//! The hole and radius fixes in the plugin (CamCraftLabs#312), natively: which finding a call
//! names, the plan on the design SolidCraft exports, the Fillet feature check, the refusals and
//! the fix area of a clicked row. The same entries run through SolidCraft headless in CI (package-tests/
//! fix-*-demo.json, fix-*-without-click.json, sequence-tests/hole-*.json).

use machinability::Settings;
use machinability::holefix::{Action, DEEP, DEEP_NARROW, EDGE_ROUND, FLAT_BOTTOM, SIZE};
use machinability_plugin::fixmore::{self, Planned, Which};
use machinability_plugin::list;
use machinability_plugin::text::t;
use serde_json::{Value, json};

fn step(name: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// What the list says under the chosen row `row`.
fn area(m: &list::Model, row: &str) -> Vec<String> {
    let mut saved = list::Saved::new(m.clone(), "");
    saved.chosen = Some(row.into());
    list::chosen(&saved)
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

/// CamCraftLabs#1669: the `timeline.edit` is planned only over a radius of plain numbers.
#[test]
fn a_radius_grows_only_over_plain_numbers() {
    let (b, _) = before("deep_slot");
    let s = Settings {
        tool_min_radius: Settings::default().tool_min_radius,
        ..six()
    };
    let a = machinability::analyze("deep_slot", &b, &s).expect("analyze");
    let mut rules = a.report.findings.iter().map(|f| f.rule_id.as_str());
    let n = rules.position(|r| r == "MACH-SMALL-RADIUS").expect("n") + 1;
    let Ok(Planned::Round(r)) = fixmore::plan(&b, &a, n, Action::GrowRadius, &s) else {
        panic!("no radius");
    };
    let grow = |radius: &str| {
        let fillet = json!({"name": "Fillet1", "type": "fillet", "definition": {"radius": radius}});
        fixmore::grow_edit(&r, &json!({"id": 17}), &fillet)
    };
    for plain in ["4", "4 mm", "125 mil", "\u{ff14} mm"] {
        let e = grow(plain).expect(plain);
        assert_eq!(
            e.commands,
            [json!({"command": "timeline.edit", "params": {"feature": 17,
                "set": {"radius": s.tool_min_radius}}})]
        );
    }
    for driven in ["pocketR", "2 dm", "2 e3"] {
        let why = grow(driven).err().unwrap_or_default();
        assert!(
            why.contains(&format!("the expression \"{driven}\"")),
            "{why}"
        );
    }
}

/// What SolidCraft drops from the fillet stands in the status line and in the reply's status.
#[test]
fn a_warning_of_the_conversion_is_shown() {
    let said = "dropped fillet turn setting (`mitre`), which chamfer does not support";
    let reply = json!({"from": "fillet", "to": "chamfer", "failing": [], "warnings": [said]});
    let warned = fixmore::warned("solid.convert_blend", &reply);
    let shown = format!("SolidCraft's solid.convert_blend said: {said}");
    assert_eq!(warned.as_deref(), Some(shown.as_str()));
    assert_eq!(fixmore::warned("timeline.edit", &reply), None);
    for none in [json!({"warnings": []}), json!({}), Value::Null] {
        assert_eq!(fixmore::warned("solid.convert_blend", &none), None);
    }
    let (b, a) = before("edge_round");
    let n = fixmore::number(&a, &b, &Which::Near([27.0, 0.0, 9.0]), &[EDGE_ROUND]).expect("n");
    let Ok(Planned::Bevel(bevel)) = fixmore::plan(&b, &a, n, Action::Chamfer, &six()) else {
        panic!("no bevel");
    };
    let e = machinability::chamferfix::bevel_edit(&bevel, &json!(9), "Fillet2");
    let o = machinability::fix::Outcome {
        rule: EDGE_ROUND.into(),
        radius: 7.0,
        corners: 1,
        score_before: 80.0,
        score_after: 90.0,
        verdict_after: String::new(),
        volume_before: 2.0,
        volume_after: 1.0,
        volume_expected: 1.0,
        gone: Vec::new(),
        kept: Vec::new(),
        new: Vec::new(),
    };
    let plain = fixmore::status(&e, &o, None);
    let status = fixmore::status(&e, &o, warned.as_deref());
    assert_eq!(status, format!("{plain} ({shown})"));
    assert_eq!(
        fixmore::reply(&e, &o, warned.as_deref())["status"],
        status.as_str()
    );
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
        let area = area(&rated.model, row).join("\n");
        match f.rule_id.as_str() {
            FLAT_BOTTOM => {
                // Its floor is too far from the other side, so no button is on.
                let grey = format!("Fix chosen: {}", t("step.no_button"));
                assert!(area.starts_with(&grey), "{area}");
                assert!(area.contains("Make it a through hole: not here"), "{area}");
                assert!(!area.contains("Drill-point"), "{area}");
            }
            DEEP => {
                // Only what works: the other ways, if any, are rows to click.
                assert!(area.starts_with("Fix chosen: Shorten the hole: "), "{area}");
                assert!(!area.contains("not here"), "{area}");
            }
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
    let area = area(&rated.model, row);
    let grey = format!("Fix chosen: {}", t("step.no_button"));
    let all = format!("Fix all corners: {}", t("fix.area.no_corners"));
    let start = [&grey, &all, t("fix.area.suggested")];
    assert_eq!(area[..3], start, "{area:?}");
    assert!(area[3].starts_with("- "), "{area:?}");
}

/// CamCraftLabs#573: the deep narrow slot of the design SolidCraft exports is widened by one
/// `solid.offset_face` of all its walls; SolidCraft doing nothing fails the check after it.
#[test]
fn a_slot_is_widened_on_the_design_solidcraft_exports() {
    let (b, a) = before("deep_slot");
    let n = fixmore::number(&a, &b, &Which::Near([0.0, 0.0, 20.0]), &[DEEP_NARROW]).expect("n");
    let Ok(Planned::Edit(e)) = fixmore::plan(&b, &a, n, Action::Widen, &six()) else {
        panic!("no edit");
    };
    assert_eq!(e.commands.len(), 1);
    assert_eq!(e.commands[0]["command"], "solid.offset_face");
    assert_eq!(e.commands[0]["params"]["distance"], -1.5);
    assert!(e.volume_change < 0.0, "{}", e.volume_change);
    let why = fixmore::check(&e, &b, &a, &step("deep_slot"), &six())
        .err()
        .unwrap_or_default();
    assert!(why.contains("still finds MACH-DEEP-NARROW"), "{why}");
    // Another rule's fix is refused on this row.
    let why = fixmore::plan(&b, &a, n, Action::Chamfer, &six())
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("this fix is for MACH-EDGE-ROUND only"),
        "{why}"
    );
}

/// CamCraftLabs#573: a round outside edge is made a chamfer by its Fillet feature only, with that
/// feature's own edges; the plan says what it does, and the rating's fix area offers it.
#[test]
fn a_round_edge_becomes_a_chamfer_in_its_fillet_feature() {
    let (b, a) = before("edge_round");
    let n = fixmore::number(&a, &b, &Which::Near([27.0, 0.0, 9.0]), &[EDGE_ROUND]).expect("n");
    let Ok(Planned::Bevel(bevel)) = fixmore::plan(&b, &a, n, Action::Chamfer, &six()) else {
        panic!("no bevel");
    };
    assert!((bevel.radius - 7.0).abs() < 1e-6, "{bevel:?}");
    let made = json!({"id": 9, "name": "Fillet2"});
    let fillet = json!({"id": 9, "name": "Fillet2", "type": "fillet", "type_name": "Fillet",
        "definition": {"edges": [[30, 0, 12]], "radius": "edgeSize", "tangent_chain": true}});
    let (id, name) = fixmore::fillet_feature(&made, &fillet).expect("fillet");
    assert_eq!(fixmore::chamferable(&fillet, &name), Ok(()));
    let e = machinability::chamferfix::bevel_edit(&bevel, &id, &name);
    assert_eq!(e.commands.len(), 1);
    let command = e.commands[0]["command"].as_str().expect("name");
    assert!(machinability_plugin::manifest::COMMANDS.contains(&command));
    // What SolidCraft gets: the feature and its new type. A size would replace the expression.
    let on = machinability_plugin::onbody::on_body(command, &e.commands[0]["params"], "Block");
    assert_eq!(
        (
            command,
            machinability_plugin::lengths::with_units(command, &on)
        ),
        (
            "solid.convert_blend",
            json!({"feature": 9, "target": "chamfer"})
        )
    );
    // SolidCraft doing nothing fails the check: the round is still there.
    let why = fixmore::check(&e, &b, &a, &step("edge_round"), &six())
        .err()
        .unwrap_or_default();
    assert!(why.contains("still finds MACH-EDGE-ROUND"), "{why}");
    // A fillet that picks faces, or is not of constant radius, is refused with its name.
    let mut faces = fillet.clone();
    faces["definition"] = json!({"faces": [[0, 0, 20]], "radius": "7"});
    let why = fixmore::chamferable(&faces, "Fillet2")
        .err()
        .unwrap_or_default();
    assert!(why.contains("\"Fillet2\" picks faces, not edges"), "{why}");
    let mut chord = fillet.clone();
    chord["definition"]["type"] = json!("chord");
    assert!(fixmore::chamferable(&chord, "Fillet2").is_err());
    // An edited feature after the timeline marker is not built: the call must fail.
    assert!(fixmore::failing(&json!({"feature": 9, "rolled_back": true})).is_some());
    assert_eq!(
        fixmore::failing(&json!({"feature": 9, "rolled_back": false})),
        None
    );
    // The rating offers the chamfer on the row.
    let rated = machinability_plugin::rate(&step("edge_round"), &six(), &["Block".into()], &[])
        .expect("rate");
    let row = rated.reply["findings"][n - 1]["row"].as_str().expect("row");
    let area = area(&rated.model, row).join("\n");
    assert!(
        area.contains("Chamfer instead of the round: R7.00 round made"),
        "{area}"
    );
}
