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
fn the_corner_fix_rounds_the_sharp_inside_edges_and_the_outside_corners_behind_them() {
    let (c, b) = part("draft");
    let plan = fix::plan(&c, &b, Kind::Corners, None).expect("plan");
    assert_eq!(plan.targets.len(), 1);
    let [(inside, i), (outside, o)] = plan.commands.as_slice() else {
        panic!("{:?}", plan.commands);
    };
    assert_eq!(
        (inside.as_str(), outside.as_str()),
        ("solid.fillet", "solid.fillet")
    );
    // The pocket's four upright edges and the four edges of its floor.
    assert_eq!(i["edges"].as_array().expect("edges").len(), 8);
    // Half the nominal wall of 2 mm.
    assert_eq!(i["radius"], json!(1.0));
    // Behind them (CamCraftLabs#614): the box's four upright outside edges, with the inside
    // radius plus the wall. The four bottom edges lie in the parting plane and stay sharp.
    let edges = o["edges"].as_array().expect("edges");
    assert_eq!(edges.len(), 4, "{edges:?}");
    for e in edges {
        let p: Vec<f64> = e
            .as_array()
            .expect("point")
            .iter()
            .filter_map(|x| x.as_f64())
            .collect();
        assert!(
            (p[0].abs() - 30.0).abs() < 1e-6 && (p[1].abs() - 20.0).abs() < 1e-6,
            "{p:?}"
        );
    }
    assert_eq!(o["radius"], json!(3.0));
    assert_eq!(plan.outside, [3.0]);
    assert_eq!(
        fix::status(&plan),
        "Rounded the inside corners of 1 finding with R1 and the outside corners behind them with R3. Undo to go back."
    );
}

/// `filleted` is the `draft` box with only its inside corners rounded R1
/// (tools/mold-parts/filleted.json, as SolidCraft exported it): the corner patches are tangent
/// to the roundings, so no inside corner is left, but its square outside corners are each a
/// lump of 3.24 mm across, 1.62 x the 2 mm wall (CamCraftLabs#614).
#[test]
fn the_rounded_part_has_only_its_square_outside_corners_left() {
    let (check, brep) = part("filleted");
    assert_eq!(fix::left(&check, Kind::Draft), 2);
    assert_eq!(check.report.findings.len(), 3, "{:#?}", check.report);
    let corner = check
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MOLD-CORNER")
        .expect("the outside corner finding");
    assert!(
        corner
            .what
            .contains("4 thick outside corner(s) behind inside radius R1.00"),
        "{}",
        corner.what
    );
    let measured = corner.why.measured.clone().unwrap_or_default();
    assert!(
        measured.contains("3.24 mm (1.62 x wall 2.00 mm)"),
        "{measured}"
    );
    assert!(measured.contains("outside radius 0.00 mm"), "{measured}");
    let limit = corner.why.limit.clone().unwrap_or_default();
    assert!(limit.contains("outside radius R3.00"), "{limit}");
    assert!(
        corner.why.text.contains("our own choice"),
        "{}",
        corner.why.text
    );
    let doc = corner.why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("Bayer") && doc.contains("p. 21"), "{doc}");
    assert!(doc.contains("TDM-1") && doc.contains("p. 64"), "{doc}");

    // Round corners: one fillet of the four upright outside edges, R3 (inside R1 + wall 2).
    let plan = fix::plan(&check, &brep, Kind::Corners, None).expect("plan");
    let [(command, params)] = plan.commands.as_slice() else {
        panic!("{:?}", plan.commands);
    };
    assert_eq!(command, "solid.fillet");
    assert_eq!(params["edges"].as_array().expect("edges").len(), 4);
    assert_eq!(params["radius"], json!(3.0));
    assert_eq!(plan.radius, None);
    assert_eq!(
        fix::status(&plan),
        "Rounded the outside corners of 1 finding with R3. Undo to go back."
    );
}

/// The check after the outside fix accepts it when the outside corner finding is gone.
#[test]
fn the_outside_corner_fix_is_accepted_when_its_finding_is_gone() {
    let (before, brep) = part("filleted");
    let plan = fix::plan(&before, &brep, Kind::Corners, None).expect("plan");
    assert!(fix::judge(&before, &before, &plan).is_err());
    let mut after = before.clone();
    after.report.findings.retain(|f| f.rule_id != "MOLD-CORNER");
    assert_eq!(fix::judge(&before, &after, &plan), Ok(()));
    assert_eq!(fix::left(&after, Kind::Corners), 0);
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
