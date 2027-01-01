//! Every length that the plugin sends to SolidCraft names its unit (CamCraftLabs#1669, lengths.rs).
//! The same through SolidCraft headless, in an inch design: sequence-tests/inch-*.json.
//! Original tests.

use machinability::jaws::{JawType, Sizes};
use machinability::{Settings, jaws_script};
use machinability_plugin::lengths::{mm, sent, with_units};
use machinability_plugin::partial;
use serde_json::{Value, json};

/// The parameters that may hold plain numbers: points (mm in every design), directions, turns in
/// degrees, and what has no unit.
const PLAIN: [&str; 9] = [
    "angle", "axis", "base", "center", "color", "corner", "feature", "opacity", "origin",
];

/// The keys of `params` that hold a plain number and are not in [`PLAIN`].
fn plain(params: &Value) -> Vec<String> {
    fn has_number(v: &Value) -> bool {
        match v {
            Value::Array(a) => a.iter().any(has_number),
            other => other.is_number(),
        }
    }
    let fields = params.as_object().expect("parameters");
    let named = fields.iter().filter(|(_, v)| has_number(v));
    named
        .map(|(k, _)| k.clone())
        .filter(|k| !PLAIN.contains(&k.as_str()))
        .collect()
}

#[test]
fn each_length_of_a_solid_command_gets_its_unit_and_a_point_stays_a_number() {
    let cut = json!({"radius": 2, "height": 5.5, "base": [1, 2, 3], "axis": [0, 0, 1],
        "operation": "cut", "targets": ["Part"]});
    let sent = with_units("solid.cylinder", &cut);
    assert_eq!(sent["radius"], "2mm");
    assert_eq!(sent["height"], "5.5mm");
    for key in ["base", "axis", "operation", "targets"] {
        assert_eq!(sent[key], cut[key], "{key}");
    }
    let sent = with_units(
        "solid.move",
        &json!({"translate": [1, -2.5, 0], "angle": 90}),
    );
    assert_eq!(
        sent,
        json!({"translate": ["1mm", "-2.5mm", "0mm"], "angle": 90})
    );
    // A length with its unit stays: the corner reliefs and the moved slot name it themselves.
    let named = json!({"radius": "3.9mm", "taper": "2 deg"});
    assert_eq!(with_units("solid.cylinder", &named), named);
}

#[test]
fn a_timeline_command_names_the_unit_where_it_holds_the_feature() {
    let add = json!({"feature": {"type": "offset_face", "distance": -0.5, "faces": [[1, 2, 3]]}});
    assert_eq!(
        with_units("timeline.add", &add)["feature"],
        json!({"type": "offset_face", "distance": "-0.5mm", "faces": [[1, 2, 3]]})
    );
    assert_eq!(
        with_units(
            "timeline.edit",
            &json!({"feature": 7, "set": {"radius": 4.0}})
        ),
        json!({"feature": 7, "set": {"radius": "4mm"}})
    );
    let chamfer = json!({"feature": 9, "command": "solid.chamfer",
        "params": {"edges": [[30, 0, 12]], "distance": 7.0}});
    assert_eq!(
        with_units("timeline.redefine", &chamfer)["params"],
        json!({"edges": [[30, 0, 12]], "distance": "7mm"})
    );
    // The fillet that tests a corner, and makes it in a moved component.
    let test = partial::feature(&[], 1.3, "Part");
    assert_eq!(with_units("timeline.add", &test), test);
    assert_eq!(test["feature"]["radius"], mm(1.3));
}

#[test]
fn what_a_plugin_keeps_in_the_design_stays_as_it_is() {
    let kept = json!({"document": {"radius": 3.9}, "radius": 3.9});
    assert_eq!(with_units("storage.set", &kept), kept);
    assert_eq!(sent("storage.set", &kept), kept.to_string());
    assert_eq!(with_units("timeline.delete", &kept), kept);
}

#[test]
fn no_command_that_draws_the_jaws_has_a_length_without_its_unit() {
    let data = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/machinability/parts/clean.brep.json"
    );
    let s = Settings::default();
    let (brep, a) = machinability::analyze_with_brep(data, &s).expect("analyze");
    let sizes = Sizes::load().expect("sizes");
    let drawn = machinability_plugin::jaws::draw(&brep, 0, JawType::Plain, &s, &sizes, &a);
    let script = jaws_script::commands(&drawn.expect("jaws"), &sizes, &[]);
    assert!(script.iter().any(|(c, _)| c == "solid.move"));
    for (command, params) in &script {
        let sent = with_units(command, params);
        assert_eq!(plain(&sent), Vec::<String>::new(), "{command} {sent}");
        assert_eq!(sent["corner"], params["corner"]);
    }
}
