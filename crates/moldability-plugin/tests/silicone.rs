//! The silicone mold as a process of the dialog and of the panel (CamCraftLabs#961): its fields,
//! what they are read into, and a check of an example part from the STEP text to the panel, the
//! reply and the advice of the tab Pour.
//! Provenance: our own tests on our own parts (data/mold/examples).

use moldability_plugin::options::{FIELDS, check_schema, dialog_values, settings};
use moldability_plugin::{Checked, silicone};
use serde_json::{Value, json};

const PROCESS: &str = "resin-silicone";

fn checked(part: &str, values: &Value) -> Checked {
    let p = format!(
        "{}/../../data/mold/examples/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(p).expect("a part");
    let s = settings(values).expect("settings");
    moldability_plugin::check(&text, &s, &["Part".to_string()], &[]).expect("check")
}

fn titles(schema: &Value, key: &str) -> Vec<(String, String)> {
    let list = schema["properties"][key]["oneOf"].as_array().expect(key);
    let text = |v: &Value| v.as_str().expect("text").to_string();
    list.iter()
        .map(|c| (text(&c["const"]), text(&c["title"])))
        .collect()
}

#[test]
fn the_dialog_offers_the_silicone_mold_with_its_fields() {
    let schema = check_schema().expect("schema");
    let processes = titles(&schema, "process");
    let ours = processes
        .iter()
        .find(|(id, _)| id == PROCESS)
        .expect("the process");
    assert!(ours.1.contains("silicone"), "{}", ours.1);
    // What is cast: a resin with values, the user's own, and the filled mixes.
    let materials = titles(&schema, "material");
    for id in [
        "smooth-cast-300",
        "resin-own",
        "jesmonite-ac100",
        "jesmonite-ac830",
        "filled-own",
    ] {
        let m = materials.iter().find(|(have, _)| have == id).expect(id);
        assert!(m.1.ends_with("(cast in a silicone mold)"), "{}", m.1);
    }
    // The silicones: the user's own first, then every grade with values of its own.
    let silicones = titles(&schema, "silicone");
    assert_eq!(silicones[0].0, "");
    for id in [
        "mold-star-30",
        "dragon-skin-10-slow",
        "smooth-sil-940",
        "bbdino-super-elastic",
        "bbdino-30a",
    ] {
        assert!(silicones.iter().any(|(have, _)| have == id), "{id}");
    }
    // A family row has no values of one grade and is not offered.
    assert!(
        !silicones
            .iter()
            .any(|(id, _)| id == "mold-star" || id == "smooth-sil")
    );
    assert_eq!(titles(&schema, "backing")[0].0, "");
    // Every field is in the dialog with a title, and is kept with the settings. A heading stands
    // above the first field of each of the two sections only (CamCraftLabs#1505).
    let props = schema["properties"].as_object().expect("properties");
    let mut headings = Vec::new();
    for key in silicone::FIELDS {
        let field = props.get(key).unwrap_or_else(|| panic!("no field {key}"));
        assert!(
            field["title"].as_str().is_some_and(|t| !t.is_empty()),
            "{key}"
        );
        if let Some(heading) = field["x-solidcraft-section"].as_str() {
            assert!(heading.contains("Silicone mold"), "{key}");
            headings.push(heading);
        }
        assert!(!FIELDS.contains(&key), "{key} is listed twice");
    }
    assert_eq!(headings.len(), 2);
    assert_ne!(headings[0], headings[1]);
    assert_eq!(props.len(), FIELDS.len() + silicone::FIELDS.len());
    assert_eq!(props["silicone_over"]["default"], 12.7);
    let kept = dialog_values(
        &json!({"process": PROCESS, "silicone": "mold-star-30", "vibration": true, "other": 1}),
    );
    assert_eq!(
        kept,
        json!({"process": PROCESS, "silicone": "mold-star-30", "vibration": true})
    );
}

#[test]
fn the_fields_are_read_into_the_check_and_zero_is_not_given() {
    let values = json!({
        "process": PROCESS, "material": "resin-own",
        "silicone": "bbdino-30a", "backing": "bbdino-super-elastic",
        "silicone_viscosity": 5000, "silicone_pot_life": 0, "silicone_density": 0,
        "label_weight": 2275, "label_volume": 2110,
        "elongation": 0, "modulus": 40, "backing_elongation": 800,
        "cast_viscosity": 600, "cast_pot_life": 40, "cast_density": 1.1,
        "silicone_over": 10, "pressure": 4, "vacuum": 30, "vacuum_time": 5,
        "vacuum_in_box": true, "vibration": true, "room": 18, "box_height": 120,
        "off_board": true, "fill_up": "same",
        "all_directions": true, "box_length": 80, "box_width": 60, "silicone_filled": true,
    });
    let s = settings(&values).expect("settings");
    assert_eq!(
        (s.process.as_str(), s.material.as_str()),
        (PROCESS, "resin-own")
    );
    let a = &s.silicone;
    assert_eq!(a.silicone.as_deref(), Some("bbdino-30a"));
    assert_eq!(a.backing.as_deref(), Some("bbdino-super-elastic"));
    assert_eq!(a.typed.viscosity_cp, Some(5000.0));
    assert_eq!((a.typed.pot_life_min, a.typed.density_g_cm3), (None, None));
    assert_eq!(
        (a.typed.net_weight_g, a.typed.net_volume_ml),
        (Some(2275.0), Some(2110.0))
    );
    assert_eq!(
        (a.elongation_pct, a.modulus_psi, a.backing_elongation_pct),
        (None, Some(40.0), Some(800.0))
    );
    assert_eq!(
        (
            a.cast.viscosity_cp,
            a.cast.pot_life_min,
            a.cast.density_g_cm3
        ),
        (Some(600.0), Some(40.0), Some(1.1))
    );
    assert_eq!(
        (a.over_mm, a.pressure_bar, a.vacuum_mbar, a.vacuum_min),
        (Some(10.0), Some(4.0), Some(30.0), Some(5.0))
    );
    assert!(a.vacuum_in_box && a.vibration && a.fill == mold::silicone_ask::Fill::Same && !a.board);
    assert_eq!((a.room_c, a.box_mm), (Some(18.0), Some(120.0)));
    assert!(a.all_directions && a.silicone_filled);
    assert_eq!((a.box_length_mm, a.box_width_mm), (Some(80.0), Some(60.0)));
    // Left out: the master stands on the board and the mold is turned over, as the command line has it.
    let plain = settings(&json!({"process": PROCESS})).expect("defaults");
    assert_eq!(plain.material, "smooth-cast-300");
    assert_eq!(plain.silicone, mold::silicone_ask::SiliconeAsk::default());
    assert!(plain.silicone.board);
    // Saved for a silicone mold, they do not reach another process, even when one is wrong.
    let other =
        settings(&json!({"process": "injection", "silicone": "nope", "silicone_viscosity": "x"}));
    assert_eq!(
        other.expect("injection").silicone,
        mold::silicone_ask::SiliconeAsk::default()
    );
    // For the silicone mold a wrong one is refused by its name.
    let e =
        settings(&json!({"process": PROCESS, "silicone_viscosity": "x"})).expect_err("no number");
    assert!(e.contains("silicone_viscosity"), "{e}");
    let e = settings(&json!({"process": PROCESS, "material": "pp"})).expect_err("a plastic");
    assert!(e.contains("silicone"), "{e}");
}

/// The grooved ring of CamCraftLabs#970 through the whole plugin: 25 % of stretch beside a face
/// coat of 300 % and a backing of 1000 %.
#[test]
fn a_check_fills_the_panel_the_reply_and_the_advice() {
    let values = json!({"process": PROCESS, "silicone": "smooth-sil-940", "backing": "bbdino-super-elastic"});
    let c = checked("grooved-ring", &values);
    assert_eq!(c.reply["process"], PROCESS);
    assert_eq!(c.reply["rules"], json!({"RESIN-STRETCH": 1}));
    let finding = &c.reply["findings"][0];
    assert_eq!(finding["severity"], "note");
    assert!(
        finding["limit"]
            .as_str()
            .expect("limit")
            .contains("the face coat sets the limit")
    );
    // The facts of the check are in the reply for a script.
    let facts = &c.reply["silicone"];
    assert!((facts["most_stretch_pct"].as_f64().expect("pct") - 25.0).abs() < 0.5);
    assert_eq!(facts["pockets"], json!([0, 0]));
    assert_eq!(facts["silicone"]["viscosity_cp"], 35000.0);
    assert_eq!(facts["cast"]["missing"], json!(["viscosity", "density"]));
    // The details of the panel have the lines of the check.
    let details = c.panel.details.join("\n");
    for want in [
        "the silicone must stretch by at least 25",
        "35000 cP, pot life 30 min, 1.18 g/cm3",
        "no bubble sizes, because these are not known",
        "not a flow simulation and not a stress analysis",
    ] {
        assert!(details.contains(want), "no {want:?} in {details}");
    }
    // Nothing of the check is left open, and no mold is offered for this process.
    assert!(c.panel.steps.open.is_empty(), "{:?}", c.panel.steps.open);
    assert!(!c.panel.steps.mold);
    // The tab Pour has the advice for a silicone mold.
    let advice = c.panel.pour.advice.as_ref().expect("advice");
    assert_eq!(advice.steps.len(), 11);
    assert!(
        c.reply["pour"]["steps"]
            .as_array()
            .is_some_and(|s| s.len() == 11)
    );
}

/// Trapped air is a costly finding with its faces: the blind pocket facing down, the master held
/// off the board, keeps its 3.6 cm3.
#[test]
fn trapped_air_is_a_finding_of_the_panel() {
    let values =
        json!({"process": PROCESS, "pull": "+z", "off_board": true, "silicone": "mold-star-30"});
    let c = checked("blind-pocket", &values);
    assert_eq!(c.reply["rules"], json!({"RESIN-AIR": 1}));
    assert_eq!(c.reply["findings"][0]["severity"], "costly");
    assert_eq!(c.check.marks.len(), 1);
    assert!(!c.check.marks[0].faces.is_empty());
    assert!(
        c.panel
            .findings
            .iter()
            .any(|(_, text)| text.contains("3.60 cm3")),
        "{:?}",
        c.panel.findings
    );
    assert!(c.panel.steps.consider >= 1);
    // The reply names where a vent would let that air out, for the plugin that places the ports.
    let vent = &c.reply["silicone"]["vents"][0];
    assert_eq!(vent["pour"], "silicone");
    assert!((vent["volume_cm3"].as_f64().expect("cm3") - 3.6).abs() < 0.05);
    assert!(vent["at"].as_array().is_some_and(|p| p.len() == 3));
    // All six ways up on request, the thinnest wall and the amount always.
    let all =
        json!({"process": PROCESS, "pull": "+z", "all_directions": true, "cast_density": 1.1});
    let c6 = checked("blind-pocket", &all);
    assert_eq!(
        c6.reply["silicone"]["directions"].as_array().map(Vec::len),
        Some(6)
    );
    assert!(
        c6.panel
            .details
            .join("\n")
            .contains("The mold loses the least of the shape with -Z up")
    );
    assert!(c6.reply["silicone"]["thin_wall"]["mm"].as_f64().is_some());
    // With +Z up the board closes the pocket, so no silicone runs into it: no narrowest space.
    assert!(c6.reply["silicone"]["narrow_gap"].is_null());
    // Turned over, the pocket is 15 mm wide: in the reply and in the details.
    let turned = checked("blind-pocket", &json!({"process": PROCESS, "pull": "-z"}));
    let gap = &turned.reply["silicone"]["narrow_gap"];
    assert!(
        (gap["mm"].as_f64().expect("mm") - 15.0).abs() < 0.05,
        "{gap}"
    );
    assert_eq!(gap["round"], false);
    let said = turned.panel.details.join("\n");
    assert!(said.contains("found on the part is about 15.00 mm wide"));
    assert!(
        (c6.reply["silicone"]["amounts"]["part_cm3"]
            .as_f64()
            .expect("cm3")
            - 56.4)
            .abs()
            < 0.1
    );
    assert_eq!(c.reply["silicone"]["directions"], json!([]));
    // On the board the pocket is closed by the board, and the details say so.
    let on_board = checked("blind-pocket", &json!({"process": PROCESS, "pull": "+z"}));
    assert_eq!(on_board.reply["finding_count"], 0);
    assert!(
        on_board
            .panel
            .details
            .join("\n")
            .contains("The board closes 3.60 cm3")
    );
}

#[test]
fn make_mold_is_refused_for_a_silicone_mold_with_the_reason() {
    let e = mold::silicone_check::refuse_make(PROCESS).expect_err("refused");
    assert!(e.contains("mold make"), "{e}");
    // The plugin's own Make mold refuses it with the same reason.
    let s = mold::Settings {
        process: PROCESS.into(),
        ..mold::Settings::default()
    };
    let own = moldability_plugin::make_mold::settings(&s, None, None, "Body1").err();
    assert_eq!(own, Some(e));
    assert!(mold::silicone_check::refuse_make("injection").is_ok());
}
