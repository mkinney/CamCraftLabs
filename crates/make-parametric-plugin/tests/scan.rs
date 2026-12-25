//! The scan and the grouping on the synthetic plate (tests/common): every plain number is found
//! with its feature, field, unit and value, expressions and read-only dimensions are left out,
//! the four equal holes make one group named for the M6 clearance drill, and single values stay
//! unticked unless they are a main size. CamCraftLabs#742.

mod common;

use make_parametric_plugin::group::{Group, unique};
use make_parametric_plugin::scan::{self, Quantity, Source, is_plain};
use serde_json::json;
use std::collections::HashSet;

fn plate_groups() -> Vec<Group> {
    make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &common::list())
}

fn by_name<'a>(groups: &'a [Group], name: &str) -> &'a Group {
    groups
        .iter()
        .find(|g| g.name == name)
        .unwrap_or_else(|| panic!("no group {name} in {groups:#?}"))
}

#[test]
fn plain_numbers_with_or_without_a_unit() {
    for yes in [
        "6.6", " 10 ", "-2", "+3", "6.6 mm", "0.25in", "90 deg", "1e3", ".5", "2°",
    ] {
        assert!(is_plain(yes), "{yes} is a plain number");
    }
    for no in [
        "wall",
        "wall*2",
        "d3",
        "10 + 2",
        "",
        "mm",
        "inf",
        "NaN",
        "6.6 mm + 1",
        "2 * pi",
    ] {
        assert!(!is_plain(no), "{no} is not a plain number");
    }
}

#[test]
fn the_scan_lists_each_plain_input_with_feature_field_unit_and_value() {
    let features = scan::features(&common::doc());
    let details = common::details();
    let inputs = scan::inputs(
        &common::list(),
        &features,
        &scan::sketch_dims(&details),
        &scan::operations(&details),
    );
    let params: Vec<&str> = inputs.iter().map(|i| i.param.as_str()).collect();
    // d21 and d34 are expressions, `span` is a driven (read-only) dimension, `wall` a user
    // parameter: none is listed.
    assert_eq!(
        params,
        [
            "d1", "d2", "d20", "d3", "d4", "d5", "d6", "d7", "d8", "d9", "d10", "d11", "d12",
            "d13", "d30", "d31", "d32", "d33", "d40"
        ]
    );
    let hole = inputs.iter().find(|i| i.param == "d8").expect("d8");
    assert_eq!(
        (
            hole.source,
            hole.owner.as_str(),
            hole.owner_type.as_str(),
            hole.field.as_str()
        ),
        (Source::Feature, "Hole3", "Hole", "Diameter")
    );
    assert_eq!((hole.unit.as_str(), hole.value), ("mm", 6.6));
    let dim = inputs.iter().find(|i| i.param == "d1").expect("d1");
    assert_eq!(
        (dim.source, dim.owner.as_str(), dim.field.as_str()),
        (Source::Sketch, "Sketch1", "LinearDimension")
    );
    let pocket = inputs.iter().find(|i| i.param == "d30").expect("d30");
    assert_eq!(pocket.operation, "cut");
    let angle = inputs.iter().find(|i| i.param == "d40").expect("d40");
    assert_eq!(angle.quantity, Quantity::Angle);
}

#[test]
fn four_equal_holes_make_one_ticked_group_named_for_the_m6_clearance_drill() {
    let groups = plate_groups();
    let holes = by_name(&groups, "m6_clearance");
    assert!(holes.ticked);
    assert_eq!(holes.owners(), ["Hole1", "Hole2", "Hole3", "Hole4"]);
    assert_eq!(holes.display, "6.6 mm");
    // The parameter keeps the number as written, with the input's unit.
    assert_eq!(
        (holes.expression.as_str(), holes.unit.as_deref()),
        ("6.6", Some("mm"))
    );
    let depth = by_name(&groups, "hole_depth");
    assert!(depth.ticked);
    assert_eq!(depth.members.len(), 4);
    let fillets = by_name(&groups, "fillet_radius");
    assert!(fillets.ticked);
    assert_eq!(fillets.owners(), ["Fillet1", "Fillet2"]);
}

#[test]
fn equal_values_of_another_kind_are_another_group() {
    let groups = plate_groups();
    // The extrude's 10 is the plate's thickness, not a hole depth.
    let thickness = by_name(&groups, "plate_thickness");
    assert_eq!(thickness.owners(), ["Extrude1"]);
    // Block's length and width are both 20 but name different sizes.
    assert_eq!(by_name(&groups, "block_length").owners(), ["Block"]);
    assert_eq!(by_name(&groups, "block_width").owners(), ["Block"]);
}

#[test]
fn a_value_used_once_is_unticked_unless_it_is_a_main_size() {
    let groups = plate_groups();
    for main in [
        "plate_thickness",
        "block_length",
        "block_width",
        "block_height",
    ] {
        assert!(by_name(&groups, main).ticked, "{main} is a main size");
    }
    for once in [
        "pocket_depth",
        "sketch_length",
        "sketch_width",
        "chamfer_angle",
    ] {
        assert!(!by_name(&groups, once).ticked, "{once} is used once");
    }
    // Ticked groups come first, and the ids follow the list.
    let first_unticked = groups.iter().position(|g| !g.ticked).expect("one unticked");
    assert!(groups[first_unticked..].iter().all(|g| !g.ticked));
    let ids: Vec<String> = (1..=groups.len()).map(|k| format!("g{k}")).collect();
    assert_eq!(groups.iter().map(|g| g.id.clone()).collect::<Vec<_>>(), ids);
}

/// `Extrude1` and `Box1` are SolidCraft's own names, not names the user gave.
#[test]
fn a_feature_the_user_did_not_name_is_named_by_its_type() {
    let mut doc = common::doc();
    doc["timeline"][10]["name"] = "Box1".into();
    let mut list = common::list();
    for r in list["parameters"].as_array_mut().expect("rows") {
        if r["feature"] == "Block" {
            r["feature"] = "Box1".into();
        }
    }
    let groups = make_parametric_plugin::scan_replies(&doc, &common::details(), &list);
    for main in ["plate_thickness", "box_length", "box_width", "box_height"] {
        assert!(by_name(&groups, main).ticked, "{main} is a main size");
    }
}

#[test]
fn different_values_of_one_kind_get_different_names_and_names_stay_unique() {
    let groups = plate_groups();
    // Sketch1's 100 and Sketch2's 30 are different values: two groups, two names.
    let lengths: Vec<&str> = groups
        .iter()
        .filter(|g| g.class == "sketch_length")
        .map(|g| g.name.as_str())
        .collect();
    assert_eq!(lengths, ["sketch_length", "sketch_length_2"]);
    let mut names: Vec<&str> = groups.iter().map(|g| g.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), groups.len());
}

#[test]
fn names_are_snake_case_words() {
    use make_parametric_plugin::names::snake;
    assert_eq!(snake("PlateSketch 2"), "plate_sketch_2");
    assert_eq!(snake("Mounting plate"), "mounting_plate");
    assert_eq!(snake("M6"), "m6");
    assert_eq!(snake("-X margin"), "x_margin");
}

#[test]
fn a_named_sketch_names_its_dimensions() {
    let mut doc = common::doc();
    doc["timeline"][0]["name"] = "PlateSketch".into();
    let mut details = common::details();
    details[0]["name"] = "PlateSketch".into();
    let groups = make_parametric_plugin::scan_replies(&doc, &details, &common::list());
    assert_eq!(by_name(&groups, "plate_length").owners(), ["PlateSketch"]);
    assert_eq!(by_name(&groups, "plate_width").owners(), ["PlateSketch"]);
}

#[test]
fn a_sketch_diameter_that_fits_a_screw_is_named_for_the_screw_not_the_sketch() {
    let details = common::details();
    let inputs = scan::inputs(
        &common::list(),
        &scan::features(&common::doc()),
        &scan::sketch_dims(&details),
        &scan::operations(&details),
    );
    let mut dim = inputs.into_iter().find(|i| i.param == "d1").expect("d1");
    dim.owner = "Plate".into();
    dim.field = "DiameterDimension".into();
    for (dia, name) in [(6.6, "m6_clearance"), (47.0, "plate_dia")] {
        dim.value = dia;
        let stem = make_parametric_plugin::names::stem_of(&dim);
        assert_eq!((stem.name.as_str(), stem.main), (name, false), "{dia} mm");
    }
}

#[test]
fn a_name_of_the_design_is_never_proposed() {
    let taken = vec!["hole_dia".to_string(), "hole_dia_2".to_string()];
    assert_eq!(unique("hole_dia", &taken), "hole_dia_3");
    assert_eq!(unique("wall", &taken), "wall");
    // A reserved word or a name starting with a digit is made valid.
    assert_eq!(unique("mm", &[]), "p_mm");
    assert_eq!(unique("3d_size", &[]), "p_3d_size");
}

#[test]
fn the_drawn_vise_jaws_are_neither_inputs_nor_skips() {
    // CamCraftLabs#1085: the machinability plugin draws its `Fixture:` bodies; Make Parametric
    // must never take them for the part, in its inputs or in its skip list.
    let mut doc = common::doc();
    doc.get_mut("timeline")
        .and_then(|v| v.as_array_mut())
        .expect("timeline")
        .push(json!({"id": 9, "name": "Fixture: Fixed jaw", "type": "BoxFeature"}));
    let mut list = common::list();
    list.get_mut("parameters")
        .and_then(|v| v.as_array_mut())
        .expect("parameters")
        .push(
            json!({"name": "d50", "expression": "101.6", "unit": "mm", "value": 101.6,
                     "error": null, "source": "feature",
                     "feature": "Fixture: Fixed jaw", "input": "Width"}),
        );
    let features = scan::features(&doc);
    let details = common::details();
    let dims = scan::sketch_dims(&details);
    let inputs = scan::inputs(&list, &features, &dims, &scan::operations(&details));
    assert!(
        inputs.iter().all(|i| !i.owner.starts_with("Fixture: ")),
        "a jaw's number is an input: {inputs:#?}"
    );
    let skips = make_parametric_plugin::skip::skipped(&list, &features, &dims, &HashSet::new());
    assert!(
        skips.iter().all(|s| !s.owner.starts_with("Fixture: ")),
        "a jaw is listed as a skip: {skips:#?}"
    );
}
