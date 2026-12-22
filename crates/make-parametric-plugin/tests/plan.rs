//! Apply and Rename as plain data on the synthetic plate (tests/common): the calls of an Apply,
//! the names it refuses, and the panel's kept ticks and names, which are dropped when the design
//! changed. CamCraftLabs#742.

mod common;

use make_parametric_plugin::group::Group;
use make_parametric_plugin::plan::{Refusal, check_name, chosen, plan};
use make_parametric_plugin::scan;
use make_parametric_plugin::state;
use serde_json::json;

fn groups() -> Vec<Group> {
    make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &common::list())
}

fn id_of(groups: &[Group], name: &str) -> String {
    groups
        .iter()
        .find(|g| g.name == name)
        .map(|g| g.id.clone())
        .unwrap_or_else(|| panic!("no group {name}"))
}

#[test]
fn apply_adds_one_parameter_per_group_and_sets_every_input_in_one_change() {
    let gs = groups();
    let taken = scan::taken_names(&common::list());
    let holes = id_of(&gs, "m6_clearance");
    let pick = chosen(&json!({"groups": [holes]}), &gs).expect("chosen");
    let p = plan(&pick, &gs, &taken).expect("plan");
    assert_eq!(
        p.adds,
        [json!({"name": "m6_clearance", "expression": "6.6", "unit": "mm"})]
    );
    assert_eq!(
        p.changes,
        [
            json!({"changes": {"d4": "m6_clearance", "d6": "m6_clearance", "d8": "m6_clearance", "d10": "m6_clearance"}})
        ]
    );
    assert_eq!(p.inputs(), 4);
    // A script may name the group by its proposed name instead of its id.
    let by_name = chosen(&json!({"groups": ["m6_clearance"]}), &gs).expect("by name");
    assert_eq!(by_name, pick);
}

/// A selection of the wrong shape is refused; it never falls back to the ticked groups, which
/// an empty or missing `groups` means.
#[test]
fn a_malformed_selection_is_refused_and_not_widened_to_the_ticked_groups() {
    let gs = groups();
    for params in [
        json!({"groups": [123]}),
        json!({"groups": ["m6_clearance", 7]}),
        json!({"groups": [null]}),
        json!({"groups": "m6_clearance"}),
        json!({"groups": {"m6_clearance": true}}),
        json!({"groups": ["m6_clearance"], "names": ["holes"]}),
        json!({"groups": ["m6_clearance"], "names": {"m6_clearance": 5}}),
    ] {
        match chosen(&params, &gs) {
            Err(Refusal::BadSelection(_)) => {}
            other => panic!("{params}: {other:?}"),
        }
    }
    let ticked = gs.iter().filter(|g| g.ticked).count();
    assert!(ticked > 0);
    for params in [json!({}), json!({"groups": []}), json!({"groups": null})] {
        assert_eq!(
            chosen(&params, &gs).expect("ticked").len(),
            ticked,
            "{params}"
        );
    }
}

/// Two equal pattern quantities. With no unit SolidCraft would make the parameter a length and
/// refuse it as a quantity, so the empty unit is sent.
#[test]
fn a_count_is_added_with_the_empty_unit() {
    let mut doc = common::doc();
    let mut list = common::list();
    for (id, param) in [(21, "d50"), (22, "d51")] {
        let owner = format!("Row{id}");
        doc["timeline"]
            .as_array_mut()
            .expect("timeline")
            .push(json!({"id": id, "name": owner, "type": "RectangularPatternFeature"}));
        list["parameters"]
            .as_array_mut()
            .expect("rows")
            .push(json!({
                "name": param, "expression": "4", "unit": "", "value": 4.0, "display_value": 4.0,
                "error": null, "source": "feature", "feature": owner, "input": "Quantity"
            }));
    }
    let gs = make_parametric_plugin::scan_replies(&doc, &common::details(), &list);
    let name = "rectangular_pattern_quantity";
    let pick = chosen(&json!({}), &gs).expect("the ticked groups");
    assert!(pick.contains(&(id_of(&gs, name), name.to_string())));
    let p = plan(&pick, &gs, &scan::taken_names(&list)).expect("plan");
    let add = json!({"name": name, "expression": "4", "unit": ""});
    assert!(p.adds.contains(&add), "{:?}", p.adds);
    assert_eq!(p.changes[0]["changes"]["d50"], name);
    assert_eq!(p.changes[0]["changes"]["d51"], name);
}

#[test]
fn an_expression_with_its_own_unit_is_added_without_one() {
    let gs = groups();
    let angle = id_of(&gs, "chamfer_angle");
    let p = plan(&[(angle, "lean".into())], &gs, &[]).expect("plan");
    assert_eq!(p.adds, [json!({"name": "lean", "expression": "45 deg"})]);
    for g in &gs {
        assert_eq!(Group::from_json(&g.to_json()).as_ref(), Some(g));
    }
}

#[test]
fn without_groups_apply_takes_the_ticked_ones_with_the_names_given() {
    let gs = groups();
    let taken = scan::taken_names(&common::list());
    let holes = id_of(&gs, "m6_clearance");
    let pick = chosen(&json!({"names": {holes.clone(): "screw_hole"}}), &gs).expect("chosen");
    let ticked = gs.iter().filter(|g| g.ticked).count();
    assert_eq!(pick.len(), ticked);
    assert!(pick.contains(&(holes, "screw_hole".to_string())));
    let p = plan(&pick, &gs, &taken).expect("plan");
    assert_eq!(p.adds.len(), ticked);
    // Block's 20 x 20 x 5 and the plate's thickness are main sizes; their adds keep the unit.
    assert!(
        p.adds
            .contains(&json!({"name": "block_height", "expression": "5", "unit": "mm"}))
    );
}

#[test]
fn bad_taken_and_unknown_names_are_refused_before_any_call() {
    let gs = groups();
    let taken = scan::taken_names(&common::list());
    let holes = id_of(&gs, "m6_clearance");
    let one = |name: &str| vec![(holes.clone(), name.to_string())];
    assert_eq!(
        plan(&one("2nd"), &gs, &taken),
        Err(Refusal::BadName("2nd".into()))
    );
    assert_eq!(
        plan(&one("hole dia"), &gs, &taken),
        Err(Refusal::BadName("hole dia".into()))
    );
    // SolidCraft's reserved words are refused here, not by a command that fails later.
    for word in ["kg", "g", "mil", "nm", "if", "log", "atan2", "mod", "PI"] {
        let bad = || Refusal::BadName(word.into());
        assert_eq!(plan(&one(word), &gs, &taken), Err(bad()));
        assert_eq!(check_name(word, &holes, &gs, &taken), Err(bad()));
    }
    // `e` and `E` are refused since CamCraftLabs#751 (tests/security.rs).
    for free in ["x", "t", "oz", "kg_max"] {
        assert_eq!(check_name(free, &holes, &gs, &taken), Ok(()), "{free}");
    }
    // `wall` is a user parameter of the design, `d3` one of its inputs.
    assert_eq!(
        plan(&one("wall"), &gs, &taken),
        Err(Refusal::NameTaken("wall".into()))
    );
    assert_eq!(
        plan(&one("d3"), &gs, &taken),
        Err(Refusal::NameTaken("d3".into()))
    );
    let fillets = id_of(&gs, "fillet_radius");
    let twice = vec![(holes.clone(), "r".into()), (fillets, "r".into())];
    assert_eq!(
        plan(&twice, &gs, &taken),
        Err(Refusal::NameTaken("r".into()))
    );
    assert_eq!(plan(&[], &gs, &taken), Err(Refusal::NoneTicked));
    assert_eq!(
        chosen(&json!({"groups": ["g999"]}), &gs),
        Err(Refusal::NoGroup("g999".into()))
    );
    // Rename checks the same rules, and another group's name is taken.
    assert_eq!(
        check_name("fillet_radius", &holes, &gs, &taken),
        Err(Refusal::NameTaken("fillet_radius".into()))
    );
    assert_eq!(check_name("m6_clearance", &holes, &gs, &taken), Ok(()));
    assert!(Refusal::BadName("2nd".into()).text().contains("2nd"));
}

#[test]
fn kept_ticks_and_names_come_back_while_the_design_is_the_same() {
    let mut gs = groups();
    gs[0].name = "screw_hole".into();
    gs[0].ticked = false;
    let kept = state::load(&state::save(&gs)).expect("load");
    let merged = state::merge(groups(), &kept).expect("same design");
    assert_eq!(merged[0].name, "screw_hole");
    assert!(!merged[0].ticked);
    assert_eq!(merged[1..], groups()[1..]);
}

#[test]
fn kept_state_is_dropped_when_an_input_changed() {
    let kept = state::load(&state::save(&groups())).expect("load");
    // Hole2's diameter became an expression since the scan: its group lost an input.
    let mut list = common::list();
    let rows = list["parameters"].as_array_mut().expect("rows");
    let d6 = rows.iter_mut().find(|r| r["name"] == "d6").expect("d6");
    d6["expression"] = json!("wall * 3.3");
    let fresh = make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &list);
    assert_eq!(state::merge(fresh, &kept), None);
    assert_eq!(state::load(&json!({"other": 1})), None);
}
