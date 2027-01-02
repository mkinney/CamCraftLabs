//! Every length that a fix or **Make mold** sends to SolidCraft names its unit (CamCraftLabs#1669;
//! the rule is machinability_plugin::lengths). The same through SolidCraft headless, in an inch
//! design: sequence-tests/inch-fixes.json and inch-make-mold.json. Original tests.

use machinability_plugin::lengths::with_units;
use moldability_plugin::fix::{self, Kind};
use moldability_plugin::{make_mold, options};
use serde_json::{Value, json};

/// The parameters that may hold plain numbers: points (mm in every design), directions, planes of
/// both, and the shrinkage factor.
const PLAIN: [&str; 11] = [
    "axis", "base", "center", "corner", "edges", "face", "faces", "factor", "neutral", "origin",
    "plane",
];

fn has_number(v: &Value) -> bool {
    match v {
        Value::Array(a) => a.iter().any(has_number),
        Value::Object(o) => o.values().any(has_number),
        other => other.is_number(),
    }
}

/// Every command as it is sent: no plain number outside [`PLAIN`]. Counts the lengths named.
fn named(what: &str, commands: &[(String, Value)]) -> usize {
    let mut lengths = 0;
    for (command, params) in commands {
        let sent = with_units(command, params);
        for (key, v) in sent.as_object().expect("parameters") {
            let plain = PLAIN.contains(&key.as_str()) || key == "pull";
            assert!(
                plain || !has_number(v),
                "{what}: {command} {key} = {v} has no unit"
            );
            if *v != params[key] {
                assert!(
                    !plain,
                    "{what}: {command} {key} is a point, in mm as it was"
                );
                lengths += 1;
            }
        }
    }
    lengths
}

fn step(part: &str) -> String {
    let path = format!(
        "{}/../../data/mold/solidcraft/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_fixes_name_the_unit_of_each_radius() {
    let brep = machinability_web::step::read(&step("draft")).expect("step");
    let check = mold::check("draft", &brep, &mold::Settings::default()).expect("check");
    let corners = fix::plan(&check, &brep, Kind::Corners, None).expect("corners");
    // The inside corners and the outside corners behind them.
    assert_eq!(named("corners", &corners.commands), 2);
    let draft = fix::plan(&check, &brep, Kind::Draft, None).expect("draft");
    // A draft has an angle in degrees and no length.
    assert_eq!(named("draft", &draft.commands), 0);
}

#[test]
fn make_mold_names_the_unit_of_each_length() {
    for (part, values) in [
        ("boss", json!({"machine": "pim-150a", "material": "ps"})),
        ("draft", json!({"machine": "tormach", "material": "abs"})),
        (
            "draft",
            json!({"machine": "tormach", "material": "abs", "gate": "fan"}),
        ),
        (
            "draft",
            json!({"machine": "tormach", "material": "abs", "gate": "tunnel"}),
        ),
        (
            "thick",
            json!({"process": "gravity-permanent", "material": "aluminium-a356"}),
        ),
    ] {
        let s = options::settings(&values).expect("settings");
        let machine = options::machine(&values);
        let gate = options::gate(&values);
        let bodies = [part.to_string()];
        let planned =
            make_mold::plan(&step(part), &s, machine, gate, &bodies, &[]).expect("a planned mold");
        let all = make_mold::commands(&planned.made.plan);
        // The block alone has three.
        assert!(named(part, &all) > 3, "{part} {values}");
    }
}
