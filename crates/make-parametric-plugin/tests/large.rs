//! Designs that SolidCraft's own examples showed the plugin could not handle (CamCraftLabs#742's
//! corpus run): a feature that fails, a sketch that SolidCraft does not evaluate, more sketches
//! than one run may ask for, more groups than one Apply can make, and more inputs than one change
//! may set. The 3D sketch and the long list of groups are from the review of that run.

mod common;

use make_parametric_plugin::skip::{Reason, Skip};
use make_parametric_plugin::{
    MAX_APPLY, MAX_CHANGE_CALLS, MAX_DETAILS, manifest, plan, scan, state,
};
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
fn only_evaluated_sketches_are_asked_for_and_those_with_no_planar_constraint_last() {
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
    doc["sketches"] = json!([{"id": 1, "name": "Sketch1", "constraints": 0},
        {"id": 9, "name": "Sketch2", "constraints": 2}]);
    let calls = make_parametric_plugin::detail_calls(&doc);
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[0], ("sketch.inspect", json!({"sketch": 9})));
    assert_eq!(calls[1], ("sketch.inspect", json!({"sketch": 1})));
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
    // document.inspect, two reads of the parameters, two user-storage and three panel calls, and
    // one read of the design token (CamCraftLabs#799: once per run, component.rs `execute`).
    let fixed = 1 + 2 * scan::SOURCES.len() + 2 + 3 + 1;
    let most = MAX_DETAILS + MAX_APPLY + MAX_CHANGE_CALLS + fixed;
    assert_eq!(most, 252);
    assert!((most as u64) < manifest::HOST_CALLS);
}

#[test]
fn the_parameters_read_by_source_are_one_list() {
    let list = common::list();
    let parts: Vec<Value> = scan::SOURCES
        .iter()
        .map(|s| {
            let rows = list["parameters"].as_array().expect("rows");
            let of: Vec<&Value> = rows.iter().filter(|r| r["source"] == *s).collect();
            json!({"parameters": of})
        })
        .collect();
    let joined = scan::joined(&parts);
    let (mut a, mut b) = (scan::taken_names(&joined), scan::taken_names(&list));
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

#[test]
fn a_long_list_of_left_out_features_is_cut_and_counted() {
    let features: Vec<Value> = (0..2000)
        .map(|k| json!({"id": k, "name": format!("Loft{k}"), "type": "LoftFeature"}))
        .collect();
    let doc = json!({"timeline": features});
    let skipped = make_parametric_plugin::skipped_replies(&doc, &[], &json!({}));
    let reply = make_parametric_plugin::scan_reply(&[], &skipped);
    assert_eq!(reply["skipped"].as_array().map(Vec::len), Some(500));
    assert_eq!(reply["skipped_counts"], json!({"no_numeric_input": 2000}));
}

#[test]
fn an_apply_takes_the_first_groups_and_says_how_many_are_left() {
    let pick: Vec<(String, String)> = (0..MAX_APPLY + 3)
        .map(|k| (format!("g{k}"), format!("p{k}")))
        .collect();
    let (now, left) = plan::first(&pick, &[]);
    assert_eq!((now.len(), left), (MAX_APPLY, 3));
    assert_eq!(plan::first(&pick[..2], &[]), (&pick[..2], 0));
    // Three groups of 2,500 inputs: two fit in the 6,000 that one Apply sets. One of 7,000 is
    // applied alone.
    let chosen = |n, uses| {
        let (doc, list) = fillets(n, uses);
        let groups = make_parametric_plugin::scan_replies(&doc, &[], &list);
        let c = plan::chosen(&json!({}), &groups).expect("the ticked groups");
        let (now, left) = plan::first(&c, &groups);
        (now.len(), left)
    };
    assert_eq!(chosen(3, 2500), (2, 1));
    assert_eq!(chosen(2, 7000), (1, 1));
    let p = plan::Plan {
        adds: vec![],
        changes: vec![],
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

/// `n` fillets, each radius used `uses` times.
fn fillets(n: usize, uses: usize) -> (Value, Value) {
    let each = (0..n * uses).map(|k| (k, format!("Fillet{k}"), 1.0 + (k / uses) as f64));
    let (mut timeline, mut rows) = (Vec::new(), Vec::new());
    for (k, owner, r) in each {
        timeline.push(json!({"id": k, "name": owner, "type": "FilletFeature"}));
        rows.push(
            json!({"name": format!("d{k}"), "expression": r.to_string(), "unit": "mm",
            "value": r, "display_value": r, "error": null, "source": "feature",
            "feature": owner, "input": "Radius"}),
        );
    }
    (json!({"timeline": timeline}), json!({"parameters": rows}))
}

#[test]
fn more_inputs_than_one_change_may_set_are_set_in_several() {
    let (doc, list) = fillets(2, 601);
    let groups = make_parametric_plugin::scan_replies(&doc, &[], &list);
    let pick = plan::chosen(&json!({}), &groups).expect("the ticked groups");
    let p = plan::plan(&pick, &groups, &scan::taken_names(&list)).expect("plan");
    let sizes: Vec<usize> = p
        .changes
        .iter()
        .map(|c| c["changes"].as_object().map_or(0, serde_json::Map::len))
        .collect();
    assert_eq!((p.adds.len(), sizes), (2, vec![500, 500, 202]));
    for row in list["parameters"].as_array().expect("rows") {
        let name = row["name"].as_str().expect("name");
        let set: Vec<&Value> = p
            .changes
            .iter()
            .filter_map(|c| c["changes"].get(name))
            .collect();
        let g = groups
            .iter()
            .find(|g| g.members.iter().any(|m| m.param == name))
            .expect("its group");
        assert_eq!(set, [&json!(g.name)]);
    }
}

#[test]
fn the_panel_keeps_a_scan_of_thousands_of_groups_in_its_storage() {
    let (doc, list) = fillets(5000, 1);
    let fresh = make_parametric_plugin::scan_replies(&doc, &[], &list);
    assert_eq!(fresh.len(), 5000);
    let mut groups = fresh.clone();
    for g in groups.iter_mut().take(300) {
        g.ticked = true;
        g.name = format!("edge_{}", g.id);
    }
    let record = state::save(&groups);
    assert!(record.to_string().len() < 64 * 1024 / 2);
    let kept = state::load(&record).expect("load");
    assert_eq!(state::merge(fresh, &kept), Some(groups));
}

#[test]
fn a_new_parameter_with_a_proposed_name_makes_the_scan_out_of_date() {
    let (doc, mut list) = fillets(2, 1);
    let scan_now = |list: &Value| make_parametric_plugin::scan_replies(&doc, &[], list);
    let kept = state::load(&state::save(&scan_now(&list))).expect("load");
    let mut add = |name: &str| {
        let row =
            json!({"name": name, "expression": "1", "unit": "mm", "value": 1.0, "source": "user"});
        list["parameters"].as_array_mut().expect("rows").push(row);
        state::merge(scan_now(&list), &kept)
    };
    assert!(add("other").is_some());
    assert!(add("fillet_radius").is_none());
}

/// A sketch with 3D dimensions only, as `document.inspect` counts it: no planar constraint.
#[test]
fn the_dimensions_of_a_3d_sketch_are_offered() {
    let doc = json!({"timeline": [{"id": 1, "name": "Sketch1", "type": "Sketch"}],
        "sketches": [{"id": 1, "name": "Sketch1", "constraints": 0}]});
    let calls = make_parametric_plugin::detail_calls(&doc);
    assert_eq!(calls, [("sketch.inspect", json!({"sketch": 1}))]);
    let wires = json!({"id": 1, "name": "Sketch1", "constraints": [], "wire_constraints": [
        {"id": "w1", "type": "along_axis", "line": "l1", "axis": "x"},
        {"id": "w2", "type": "distance", "value": 40.0, "param": "d1", "expression": "40"},
        {"id": "w3", "type": "radius", "arc": "a1", "value": 7.0, "param": "d2", "expression": "7"}
    ]});
    let row = |name: &str, v: f64| {
        json!({"name": name, "expression": v.to_string(), "unit": "mm", "value": v,
               "display_value": v, "error": null, "source": "sketch"})
    };
    let mut list = json!({"parameters": [row("d1", 40.0), row("d2", 7.0)]});
    let details = [wires];
    let groups = make_parametric_plugin::scan_replies(&doc, &details, &list);
    let names: Vec<&str> = groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["sketch_dim", "sketch_radius"]);
    assert_eq!(groups[0].owners(), ["Sketch1"]);
    assert_eq!(
        make_parametric_plugin::skipped_replies(&doc, &details, &list),
        []
    );
    // A dimension that no sketch lists has a reason of its own: every sketch was read.
    list["parameters"][1]["name"] = json!("d3");
    let skipped = make_parametric_plugin::skipped_replies(&doc, &details, &list);
    assert_eq!(reason(&skipped, "", "d3"), Some(&Reason::UnknownDimension));
}

#[test]
fn a_name_the_user_gave_stays_when_the_groups_left_are_numbered_again() {
    let (doc, mut list) = fillets(4, 1);
    let mut before = make_parametric_plugin::scan_replies(&doc, &[], &list);
    // Proposed: fillet_radius, _2, _3, _4. The user names the last one as the first is proposed.
    (before[0].name, before[0].ticked) = ("edge".into(), true);
    before[3].name = "fillet_radius".into();
    list["parameters"][0]["expression"] = json!("edge");
    list["parameters"].as_array_mut().expect("rows").push(
        json!({"name": "edge", "expression": "1", "unit": "mm", "value": 1.0, "source": "user"}),
    );
    let mut after = make_parametric_plugin::scan_replies(&doc, &[], &list);
    state::carry(&mut after, &before, &scan::taken_names(&list));
    let names: Vec<&str> = after.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(
        names,
        ["fillet_radius_3", "fillet_radius_2", "fillet_radius"]
    );
    // The next click reads them back.
    let fresh = make_parametric_plugin::scan_replies(&doc, &[], &list);
    let kept = state::load(&state::save(&after)).expect("load");
    assert_eq!(state::merge(fresh, &kept), Some(after));
}
