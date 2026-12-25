//! Every command that a hole or slot fix plans on SolidCraft's exports names the part's body, so a
//! fixture that touches the part stays whole (CamCraftLabs#1250), and the same for the Moldability
//! plugin's draft and corner fixes (CamCraftLabs#1305). The same through SolidCraft headless:
//! sequence-tests/fixture-*.json. Original tests.

use machinability::Settings;
use machinability::holefix::{Action, DEEP, DEEP_NARROW};
use machinability_plugin::fixmore::{self, Planned, Which};
use machinability_plugin::onbody::on_body;
use serde_json::{Value, json};

fn planned(part: &str, near: [f64; 3], rule: &str, act: Action) -> (String, Value) {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let s = Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    let b = machinability_web::step::read(&std::fs::read_to_string(path).unwrap()).unwrap();
    let a = machinability::analyze(part, &b, &s).unwrap();
    let n = fixmore::number(&a, &b, &Which::Near(near), &[rule]).unwrap();
    let Ok(Planned::Edit(e)) = fixmore::plan(&b, &a, n, act, &s) else {
        panic!("no edit of {part}");
    };
    let c = &e.commands[0];
    (c["command"].as_str().unwrap().into(), c["params"].clone())
}

#[test]
fn a_hole_and_a_slot_fix_name_the_parts_body() {
    let (command, params) = planned("deep_hole", [0.0, 0.0, 20.0], DEEP, Action::Shorten);
    let got = on_body(&command, &params, "Part");
    assert_eq!(command, "solid.cylinder");
    assert_eq!(got["targets"], json!(["Part"]));
    assert_eq!(got["height"], params["height"]);

    let (command, params) = planned("deep_slot", [0.0, 0.0, 20.0], DEEP_NARROW, Action::Widen);
    let got = on_body(&command, &params, "Part");
    assert_eq!(command, "solid.offset_face");
    assert_eq!(got["body"], "Part");
    assert_eq!(got["faces"], params["faces"]);
}

#[test]
fn a_draft_step_names_the_parts_body() {
    // The Moldability plugin's Fix draft (CamCraftLabs#1305): `solid.draft` looks its face points
    // up on every body too, and SolidCraft 0.60.2 takes `body` on it.
    let params = json!({"faces": [[0.0, 20.0, 10.0]], "angle": "3 deg", "pull": [0.0, 0.0, 1.0]});
    let got = on_body("solid.draft", &params, "Part");
    assert_eq!(got["body"], "Part");
    assert_eq!(got["faces"], params["faces"]);
    assert_eq!(got["angle"], params["angle"]);
}

#[test]
fn a_timeline_command_stays_as_it_is() {
    let params = json!({"feature": 7, "set": {"radius": 4.0}});
    assert_eq!(on_body("timeline.edit", &params, "Part"), params);
}
