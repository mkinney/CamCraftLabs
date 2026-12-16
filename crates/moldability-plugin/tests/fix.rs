//! The fixes' plans and their acceptance (CamCraftLabs#565), on the stored mold test parts. The
//! commands themselves run in SolidCraft in the package test cases (CI).

use machinability::brep::Brep;
use mold::{Check, Settings};
use moldability_plugin::fix::{self, Kind, Plan};
use serde_json::json;

fn part(name: &str) -> (Check, Brep) {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let brep = machinability_web::step::read(&text).expect("step");
    let check = mold::check(name, &brep, &Settings::default()).expect("check");
    (check, brep)
}

fn draft_plan(c: &Check, b: &Brep) -> Plan {
    fix::plan(c, b, Kind::Draft, None).expect("plan")
}

#[test]
fn the_draft_fix_runs_the_offered_steps_of_each_draft_finding() {
    let (c, b) = part("draft");
    let plan = draft_plan(&c, &b);
    assert_eq!(plan.targets.len(), 2);
    assert!(plan.skipped.is_empty());
    let offered = c.draft_script.as_ref().expect("steps")["commands"]
        .as_array()
        .expect("commands")
        .clone();
    assert_eq!(plan.commands.len(), offered.len());
    for (command, params) in &plan.commands {
        assert_eq!(command, "solid.draft");
        assert!(offered.iter().any(|s| s["params"] == *params));
    }
    // One finding alone takes one step.
    let one = fix::plan(&c, &b, Kind::Draft, Some(plan.targets[1])).expect("plan");
    assert_eq!(one.targets, [plan.targets[1]]);
    assert_eq!(one.commands.len(), 1);
}

#[test]
fn the_corner_fix_is_one_fillet_of_the_sharp_inside_edges() {
    let (c, b) = part("draft");
    let plan = fix::plan(&c, &b, Kind::Corners, None).expect("plan");
    assert_eq!(plan.targets.len(), 1);
    let [(command, params)] = plan.commands.as_slice() else {
        panic!("{:?}", plan.commands);
    };
    assert_eq!(command, "solid.fillet");
    // The pocket's four upright edges and the four edges of its floor.
    assert_eq!(params["edges"].as_array().expect("edges").len(), 8);
    // Half the nominal wall of 2 mm.
    assert_eq!(params["radius"], json!(1.0));
    assert_eq!(
        fix::status(&plan),
        "Rounded the inside corners of 1 finding with R1. Undo to go back."
    );
}

/// `filleted` is the `draft` box as Round corners leaves it (tools/mold-parts/filleted.json, as
/// SolidCraft exported it): the corner patches are tangent to the roundings.
#[test]
fn the_rounded_part_has_no_corner_finding_left() {
    let (check, _) = part("filleted");
    assert_eq!(fix::left(&check, Kind::Corners), 0, "{:#?}", check.report);
    assert_eq!(fix::left(&check, Kind::Draft), 2);
    assert_eq!(check.report.findings.len(), 2);
}

#[test]
fn a_fix_that_cannot_be_done_says_why() {
    let (c, b) = part("clean");
    let err = fix::plan(&c, &b, Kind::Draft, None).expect_err("no finding");
    assert_eq!(err, "The part has no draft finding.");
    let (c, b) = part("draft");
    let corner = fix::plan(&c, &b, Kind::Corners, None)
        .expect("plan")
        .targets[0];
    assert!(
        fix::plan(&c, &b, Kind::Draft, Some(corner))
            .expect_err("other rule")
            .contains("does not fix")
    );
    assert!(fix::plan(&c, &b, Kind::Draft, Some(99)).is_err());
    assert_eq!(fix::finding_param(&json!({"finding": 0})), Ok(None));
    assert!(fix::finding_param(&json!({"finding": "1"})).is_err());
}

#[test]
fn a_change_is_accepted_only_when_its_findings_are_gone_and_none_is_new() {
    let (before, brep) = part("draft");
    let plan = draft_plan(&before, &brep);
    assert!(
        fix::judge(&before, &before, &plan)
            .expect_err("unchanged")
            .contains("still be there")
    );
    let mut fixed = before.clone();
    fixed.report.findings.retain(|f| f.rule_id != "MOLD-DRAFT");
    assert_eq!(fix::judge(&before, &fixed, &plan), Ok(()));
    assert_eq!(fix::left(&fixed, Kind::Draft), 0);
    let mut worse = fixed.clone();
    let mut new = worse.report.findings[0].clone();
    new.rule_id = "MOLD-WALL".into();
    worse.report.findings.push(new);
    assert!(
        fix::judge(&before, &worse, &plan)
            .expect_err("a new finding")
            .contains("MOLD-WALL")
    );
}
