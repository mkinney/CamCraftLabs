//! Designs that SolidCraft's own examples showed the plugin could not handle (CamCraftLabs#742's
//! corpus run): a feature that fails, a sketch that SolidCraft does not evaluate, more sketches
//! than one run may ask for, and more groups than one Apply can make.

mod common;

use make_parametric_plugin::skip::{Reason, Skip};
use make_parametric_plugin::{MAX_APPLY, MAX_DETAILS, manifest, plan, scan, state};
use serde_json::{Value, json};

fn reason<'a>(skipped: &'a [Skip], owner: &str, param: &str) -> Option<&'a Reason> {
    skipped
        .iter()
        .find(|s| s.owner == owner && s.param == param)
        .map(|s| &s.reason)
}

#[test]
fn the_inputs_of_a_failing_feature_are_left_out_and_the_others_stay() {
    let mut doc = common::doc();
    doc["timeline"][6]["error"] = json!("the reference no longer exists");
    let groups = make_parametric_plugin::scan_replies(&doc, &common::details(), &common::list());
    let fillet = groups
        .iter()
        .find(|g| g.name == "fillet_radius")
        .expect("the other fillet");
    assert_eq!(fillet.owners(), ["Fillet2"]);
    let skipped =
        make_parametric_plugin::skipped_replies(&doc, &common::details(), &common::list());
    assert_eq!(reason(&skipped, "Fillet1", "d12"), Some(&Reason::Failing));
    assert_eq!(reason(&skipped, "Fillet2", "d13"), None);
}

#[test]
fn only_sketches_that_can_have_a_dimension_are_asked_for() {
    let mut doc = common::doc();
    // Sketch2 (9) is rolled back: the reply's sketches do not list it.
    doc["sketches"] = json!([{"id": 1, "name": "Sketch1", "constraints": 3}]);
    let calls = make_parametric_plugin::detail_calls(&doc);
    assert_eq!(
        calls,
        [
            ("sketch.inspect", json!({"sketch": 1})),
            ("timeline.inspect", json!({"feature": 2})),
            ("timeline.inspect", json!({"feature": 10})),
        ]
    );
    doc["sketches"][0]["constraints"] = json!(0);
    assert_eq!(make_parametric_plugin::detail_calls(&doc).len(), 2);
}

#[test]
fn a_sketch_that_was_not_read_is_reported_and_its_dimensions_are_not_offered() {
    let mut details = common::details();
    details.remove(2);
    let (doc, list) = (common::doc(), common::list());
    let groups = make_parametric_plugin::scan_replies(&doc, &details, &list);
    assert!(
        groups
            .iter()
            .all(|g| g.members.iter().all(|m| m.param != "d20"))
    );
    let skipped = make_parametric_plugin::skipped_replies(&doc, &details, &list);
    assert_eq!(reason(&skipped, "", "d20"), Some(&Reason::NotRead));
    assert_eq!(reason(&skipped, "Sketch2", "span"), Some(&Reason::Driven));
}

#[test]
fn an_extrude_that_was_not_read_is_not_called_a_plate() {
    let mut details = common::details();
    details.remove(1);
    let groups = make_parametric_plugin::scan_replies(&common::doc(), &details, &common::list());
    let g = groups
        .iter()
        .find(|g| g.members.iter().any(|m| m.param == "d3"))
        .expect("the extrude's distance");
    assert_eq!((g.name.as_str(), g.ticked), ("extrude_distance", false));
}

/// The calls of an Apply on the largest design stay below SolidCraft's 256 for one run.
#[test]
fn an_apply_stays_below_the_calls_one_run_may_make() {
    let rows: Vec<Value> = (0..5000)
        .map(|k| json!({"id": k, "name": format!("S{k}"), "type": "Sketch"}))
        .collect();
    let calls = make_parametric_plugin::detail_calls(&json!({"timeline": rows}));
    assert_eq!(calls.len(), MAX_DETAILS);
    // document.inspect, two parameters.list, one parameters.change, two user-storage and three
    // panel calls.
    assert!(((MAX_DETAILS + MAX_APPLY + 9) as u64) < manifest::HOST_CALLS);
}

#[test]
fn an_apply_takes_the_first_groups_and_says_how_many_are_left() {
    let pick: Vec<(String, String)> = (0..MAX_APPLY + 3)
        .map(|k| (format!("g{k}"), format!("p{k}")))
        .collect();
    let (now, left) = plan::first(&pick, MAX_APPLY);
    assert_eq!((now.len(), left), (MAX_APPLY, 3));
    assert_eq!(plan::first(&pick[..2], MAX_APPLY), (&pick[..2], 0));
    let p = plan::Plan {
        adds: vec![],
        change: json!({}),
        made: vec![("wall".into(), 4)],
    };
    assert!(plan::applied_text(&p, 0).contains("One Undo"));
    let part = plan::applied_text(&p, 3);
    assert!(part.contains("3 ticked groups are left") && part.contains("120"));
}

#[test]
fn the_groups_left_after_an_apply_keep_their_ticks_and_names() {
    let (doc, details, mut list) = (common::doc(), common::details(), common::list());
    let mut before = make_parametric_plugin::scan_replies(&doc, &details, &list);
    for g in &mut before {
        match g.name.as_str() {
            "fillet_radius" => g.name = "edge".into(),
            "pocket_depth" => (g.ticked, g.name) = (true, "wall".into()),
            _ => {}
        }
    }
    // The four holes were applied.
    for r in list["parameters"].as_array_mut().expect("rows") {
        if r["input"] == "Diameter" {
            r["expression"] = json!("m6_clearance");
        }
    }
    let mut after = make_parametric_plugin::scan_replies(&doc, &details, &list);
    state::carry(&mut after, &before, &scan::taken_names(&list));
    assert!(after.iter().all(|g| g.name != "m6_clearance"));
    assert!(after.iter().any(|g| g.name == "edge"));
    // `wall` is a parameter of the design: the group keeps its tick, and its proposed name.
    let pocket = after.iter().find(|g| g.name == "pocket_depth");
    assert!(pocket.is_some_and(|g| g.ticked));
}
