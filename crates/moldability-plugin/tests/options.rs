//! The dialog's values read into the check settings: the CLI's defaults, each field, and the
//! refusals that name their field.

use moldability_plugin::options::{
    self, PANEL, PARTING_LOWEST, check_schema, dialog_values, is_panel_event, settings,
    settings_to_save,
};
use serde_json::json;

#[test]
fn no_value_is_the_clis_defaults() {
    let s = settings(&json!({})).expect("settings");
    let d = mold::Settings::default();
    assert_eq!(s.pull, d.pull);
    assert_eq!(s.parting, d.parting);
    assert_eq!(s.material, d.material);
    assert_eq!(s.process, d.process);
    assert_eq!(s.texture_depth, None);
    assert_eq!(s.spacing, d.spacing);
}

#[test]
fn the_dialogs_defaults_are_the_clis_defaults_too() {
    let schema = check_schema().expect("schema");
    let mut values = json!({});
    for (k, f) in schema["properties"].as_object().expect("properties") {
        values[k] = f["default"].clone();
    }
    let s = settings(&values).expect("settings");
    let d = mold::Settings::default();
    assert_eq!(
        (
            s.pull,
            s.parting,
            s.material.as_str(),
            s.process.as_str(),
            s.texture_depth
        ),
        (
            d.pull,
            d.parting,
            d.material.as_str(),
            d.process.as_str(),
            None
        )
    );
    assert_eq!(values["parting"], json!(PARTING_LOWEST));
}

#[test]
fn each_field_is_read() {
    let s = settings(&json!({"material": "abs", "pull": "-y", "parting": 12.5,
                             "texture_depth": 0.05, "texture_faces": "F3,F7"}))
    .expect("settings");
    assert_eq!(s.material, "abs");
    assert_eq!(s.pull, [0.0, -1.0, 0.0]);
    assert_eq!(s.parting, Some(12.5));
    assert_eq!(s.texture_depth, Some(0.05));
    assert_eq!(s.texture_faces, vec![3, 7]);
    let every = settings(&json!({"texture_depth": 0.1})).expect("settings");
    assert!(every.texture_faces.is_empty() && every.texture_depth == Some(0.1));
    let none = settings(&json!({"texture_depth": 0, "texture_faces": "F3"})).expect("settings");
    assert_eq!(none.texture_depth, None);
    let shut = settings(&json!({"shutoff_faces": "F3, F7"})).expect("settings");
    assert_eq!(shut.shutoff_faces, vec![3, 7]);
    let e = settings(&json!({"shutoff_faces": "step"})).expect_err("not a face list");
    assert!(e.starts_with("shutoff_faces:"), "{e}");
    let leaders = settings(&json!({"flow_leaders": "F3,F7"})).expect("settings");
    assert_eq!(leaders.flow_leaders, vec![3, 7]);
    let sides = settings(&json!({"side_actions": "+y; -x"})).expect("settings");
    assert_eq!(sides.side_actions, vec![[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]]);
    assert!(
        settings(&json!({"side_actions": ""}))
            .expect("settings")
            .side_actions
            .is_empty()
    );
}

#[test]
fn a_typed_tilted_pull_is_read_as_a_unit_vector() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for values in [
        json!({"pull": "xyz", "pull_xyz": "1, 0, 1"}),
        json!({"pull_xyz": "2,0,2"}),
    ] {
        let p = settings(&values).expect("settings").pull;
        assert!((p[0] - half).abs() < 1e-9 && p[1] == 0.0 && (p[2] - half).abs() < 1e-9);
    }
    for values in [
        json!({"pull": "xyz"}),
        json!({"pull": "xyz", "pull_xyz": "0,0,0"}),
        json!({"pull": "xyz", "pull_xyz": "up"}),
        json!({"pull": "+x", "pull_xyz": "1,0,1"}),
    ] {
        let e = settings(&values).expect_err("refused");
        assert!(e.starts_with("pull_xyz"), "{values}: {e}");
    }
}

#[test]
fn a_negative_parting_height_is_the_lowest_point() {
    assert_eq!(settings(&json!({"parting": -1})).expect("s").parting, None);
    assert_eq!(
        settings(&json!({"parting": 0})).expect("s").parting,
        Some(0.0)
    );
}

#[test]
fn a_casting_process_takes_its_metal() {
    let s = settings(&json!({"process": "gravity-permanent", "material": "aluminium-a356"}))
        .expect("settings");
    assert_eq!(
        (s.process.as_str(), s.material.as_str()),
        ("gravity-permanent", "aluminium-a356")
    );
}

#[test]
fn wrong_values_are_refused_with_their_field() {
    let cases = [
        (json!({"material": "unobtainium"}), "material"),
        (
            json!({"process": "gravity-permanent", "material": "pp"}),
            "Polypropylene (PP): Gravity, permanent metal mold",
        ),
        (json!({"process": "gravity-permanent"}), "material"),
        (json!({"process": "blow-molding"}), "process"),
        (json!({"pull": "sideways"}), "pull"),
        (json!({"parting": "high"}), "parting"),
        (
            json!({"texture_depth": 0.05, "texture_faces": "top"}),
            "texture",
        ),
        (json!({"side_actions": "sideways"}), "side action"),
        (json!({"flow_leaders": "top"}), "flow_leaders"),
    ];
    for (values, word) in cases {
        let e = settings(&values)
            .err()
            .unwrap_or_else(|| panic!("{values} passed"));
        assert!(e.contains(word), "{values}: {e}");
    }
}

#[test]
fn every_choice_of_the_dialog_is_taken() {
    let schema = check_schema().expect("schema");
    let p = &schema["properties"];
    for process in p["process"]["oneOf"].as_array().expect("processes") {
        let id = process["const"].as_str().expect("id");
        // Each process with a material it takes: PP for injection, the first plastic of
        // rotational molding, the one rubber, the process's first metal.
        let material = if id == "injection" {
            "pp".to_string()
        } else if mold::rotational::is_rotational(id) {
            mold::rotational::materials().expect("plastics")[0].clone()
        } else if mold::rubber::is_rubber(id) {
            mold::rubber::materials_of().expect("rubbers")[0].clone()
        } else {
            mold::cast::metals(id).expect("metals")[0].clone()
        };
        settings(&json!({"process": id, "material": material})).expect(id);
    }
    for m in p["material"]["oneOf"].as_array().expect("materials") {
        let id = m["const"].as_str().expect("id");
        let process = if mold::material::lookup(id).is_ok() {
            "injection".to_string()
        } else if mold::rubber::materials_of()
            .expect("rubbers")
            .iter()
            .any(|r| r == id)
        {
            mold::rubber::PROCESS.to_string()
        } else {
            mold::cast::CASTING
                .iter()
                .find(|c| {
                    mold::cast::metals(c)
                        .expect("metals")
                        .iter()
                        .any(|x| x == id)
                })
                .expect("a process for the metal")
                .to_string()
        };
        settings(&json!({"process": process, "material": id})).expect(id);
    }
    // Rotational molding (CamCraftLabs#618) is a choice, takes HDPE and LDPE, and refuses PP.
    assert!(
        p["process"]["oneOf"]
            .as_array()
            .expect("processes")
            .iter()
            .any(|x| x["const"] == "rotational")
    );
    for m in ["hdpe", "ldpe"] {
        let s = settings(&json!({"process": "rotational", "material": m})).expect(m);
        assert_eq!((s.process.as_str(), s.material.as_str()), ("rotational", m));
    }
    let e = settings(&json!({"process": "rotational", "material": "pp"})).expect_err("pp");
    let takes = "takes High-density polyethylene (HDPE), Low-density polyethylene (LDPE).";
    assert!(e.contains(takes), "{e}");
    for pull in p["pull"]["oneOf"].as_array().expect("pulls") {
        match pull["const"].as_str().expect("id") {
            "pick" => assert!(settings(&json!({"pull": "pick"})).is_err()),
            "xyz" => {
                settings(&json!({"pull": "xyz", "pull_xyz": "1,0,1"})).expect("typed");
            }
            axis => {
                settings(&json!({"pull": axis})).expect("pull");
            }
        }
    }
}

#[test]
fn a_panel_click_saves_no_settings_and_a_call_with_none_keeps_them() {
    let click =
        json!({"panel": PANEL, "event": "press", "path": "check", "row": null, "value": null});
    assert!(is_panel_event(&click));
    assert_eq!(settings_to_save(&click), None);
    assert_eq!(settings_to_save(&json!({})), None);
    let given = json!({"material": "abs", "extra": 1, "pull": null});
    assert_eq!(settings_to_save(&given), Some(json!({"material": "abs"})));
    assert_eq!(dialog_values(&given), json!({"material": "abs"}));
    assert_eq!(
        options::FIELDS.len(),
        check_schema().unwrap()["properties"]
            .as_object()
            .unwrap()
            .len()
    );
}

#[test]
fn the_dialog_keeps_side_actions_beside_a_typed_or_picked_pull() {
    // Merge of #569 (side actions) with #570 (pull from a pick or typed x,y,z): both fields
    // are saved and drawn, and one check takes both.
    let given = json!({"pull": "xyz", "pull_xyz": "0,0,1", "side_actions": "+y"});
    assert_eq!(settings_to_save(&given), Some(given.clone()));
    let schema = check_schema().unwrap();
    for field in ["pull_pick", "pull_xyz", "side_actions"] {
        assert!(schema["properties"].get(field).is_some(), "{field}");
    }
    let s = settings(&given).expect("settings");
    assert_eq!(s.side_actions, vec![[0.0, 1.0, 0.0]]);
}

#[test]
fn the_dialog_takes_picked_snap_fit_arms() {
    // CamCraftLabs#615: each arm as its faces, arms separated by `;`; the field is saved and
    // drawn, and a text that is not a face list is refused.
    let given = json!({"snap_arms": "F3,F4,F5; 9,10"});
    assert_eq!(settings_to_save(&given), Some(given.clone()));
    let schema = check_schema().unwrap();
    assert!(schema["properties"].get("snap_arms").is_some());
    let s = settings(&given).expect("settings");
    assert_eq!(s.snap_arms, vec![vec![3, 4, 5], vec![9, 10]]);
    assert!(
        settings(&json!({"snap_arms": ""}))
            .expect("settings")
            .snap_arms
            .is_empty()
    );
    let e = settings(&json!({"snap_arms": "arm"})).expect_err("not faces");
    assert!(e.contains("snap arm"), "{e}");
}

/// CamCraftLabs#609: the engineering resins are in the dialog as injection plastics, and the CI
/// case check-bad-material expects SolidCraft's refusal with the plastics in the dialog's order
/// (`mold::material::ids`), or `plugin test` goes red.
#[test]
fn the_dialog_offers_the_engineering_resins_and_the_bad_material_case_follows_it() {
    let schema = check_schema().expect("schema");
    let dialog: Vec<&str> = schema["properties"]["material"]["oneOf"]
        .as_array()
        .expect("materials")
        .iter()
        .map(|m| m["const"].as_str().expect("const"))
        .collect();
    for id in ["pom", "pa66", "pa66-gf", "pa6", "pa6-gf", "pc", "tpu"] {
        assert!(dialog.contains(&id), "{id} is not in the dialog");
        settings(&json!({"process": "injection", "material": id})).expect(id);
    }
    let plastics = mold::material::ids(&mold::data::materials().expect("materials"));
    assert_eq!(&dialog[..plastics.len()], plastics.as_slice());
    let path = format!(
        "{}/package-tests/check-bad-material.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let case: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    let quoted: Vec<String> = plastics.iter().map(|id| format!("\"{id}\"")).collect();
    assert_eq!(
        case["expect"]["message"],
        format!("must be one of {}", quoted.join(", ")).as_str()
    );
}

/// The panel and the reply name the process that was checked: rotational molding is not
/// "injection" (CamCraftLabs#618), and injection and casting keep their names.
#[test]
fn the_panel_and_the_reply_name_the_process_that_was_checked() {
    let path = format!(
        "{}/../../data/mold/parts/boss.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("boss.brep.json");
    let brep = machinability::brep::Brep::from_json(&text).expect("brep");
    for values in [
        json!({"process": "rotational", "material": "hdpe"}),
        json!({"process": "rubber"}),
        json!({"process": "injection"}),
        json!({"process": "gravity-sand", "material": "bronze"}),
    ] {
        let s = settings(&values).expect("settings");
        let c = mold::check(&path, &brep, &s).expect("check");
        assert_eq!(c.process, s.process);
        let lines = moldability_plugin::report::summary_lines(&c, &["Body".into()], 0);
        // The process and the material by their names, never by their ids (CamCraftLabs#1512).
        let want = format!(
            "Process {}, material {}.",
            moldability_plugin::choices::process_name(&s.process),
            moldability_plugin::choices::material_name(&c.material).expect("material name")
        );
        assert!(lines.contains(&want), "{want}: {lines:?}");
        assert!(
            !lines.contains(&format!("Process {}, material", s.process)),
            "the raw id stands: {lines:?}"
        );
        let reply = moldability_plugin::report::reply(&c, &[], 0, 0);
        assert_eq!(reply["process"], s.process.as_str());
    }
}

/// CamCraftLabs#619: molded rubber is a process of the dialog with its one rubber and a hardness
/// field (Shore A; 0 is not given, and it applies to rubber only).
#[test]
fn the_dialog_offers_molded_rubber_with_a_hardness() {
    let schema = check_schema().expect("schema");
    let p = &schema["properties"];
    assert!(
        p["process"]["oneOf"]
            .as_array()
            .expect("processes")
            .iter()
            .any(|x| x["const"] == "rubber")
    );
    assert_eq!(p["hardness"]["default"], 0);
    let s = settings(&json!({"process": "rubber", "hardness": 70})).expect("rubber");
    assert_eq!(
        (s.process.as_str(), s.material.as_str(), s.hardness),
        ("rubber", "rubber", Some(70.0))
    );
    let s = settings(&json!({"process": "rubber", "hardness": 0})).expect("not given");
    assert_eq!(s.hardness, None);
    assert_eq!(
        settings(&json!({"hardness": 0}))
            .expect("injection")
            .hardness,
        None
    );
    for (values, word) in [
        (json!({"process": "rubber", "hardness": 150}), "Shore A"),
        (json!({"process": "rubber", "hardness": -5}), "Shore A"),
        (
            json!({"process": "injection", "hardness": 50}),
            "rubber process only",
        ),
        (
            json!({"process": "rubber", "material": "pp"}),
            "takes Rubber (one generic elastomer",
        ),
    ] {
        let e = settings(&values).expect_err("refused");
        assert!(e.contains(word), "{values}: {e}");
    }
}

/// CamCraftLabs#1512: the details name every body the check took when the design has more than
/// one, and stand quiet about it when there is only one.
#[test]
fn the_details_name_every_body_the_check_took() {
    let path = format!(
        "{}/../../data/mold/parts/boss.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("boss.brep.json");
    let brep = machinability::brep::Brep::from_json(&text).expect("brep");
    let s = settings(&json!({"process": "injection"})).expect("settings");
    let c = mold::check(&path, &brep, &s).expect("check");
    let two = moldability_plugin::report::summary_lines(&c, &["Box".into(), "Lid".into()], 0);
    let all = two.join(" ");
    assert!(all.contains("Box, Lid (2 bodies, all checked)."), "{all}");
    let one = moldability_plugin::report::summary_lines(&c, &["Box".into()], 0);
    assert!(one.iter().any(|l| l.contains("Box")), "{one:?}");
    assert!(
        !one.iter().any(|l| l.contains("bodies, all checked")),
        "{one:?}"
    );
}
