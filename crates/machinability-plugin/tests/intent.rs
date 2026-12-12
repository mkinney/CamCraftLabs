//! The machining intent kept in a design (CamCraftLabs#396): its fields, how a call changes the
//! document kept in the design, how it wins over the plugin settings, the panel's sentence and
//! the reply, and its dialog. The same runs through SolidCraft headless in CI
//! (package-tests/intent-*.json, sequence-tests/intent-in-design.json).

use machinability::Settings;
use machinability_plugin::intent::{
    self, DEFAULT_MACHINE, Intent, MACHINES, Source, apply, apply_change, change, dialog, read,
    schema, sentence, source,
};
use machinability_plugin::manifest::{RIBBON_LABELS, TOP_BUTTONS, manifest};
use machinability_plugin::{Rated, rate};
use serde_json::{Value, json};

fn step(part: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The two intents of the CI cases package-tests/intent-*.json.
fn light() -> Value {
    json!({"material": "aluminum-6061", "machine": "6", "finish": "3.2", "tool_diameter": 2})
}
fn hard() -> Value {
    json!({"material": "titanium-6al4v", "machine": "3axis", "finish": "0.8", "tool_diameter": 12})
}

/// `part` rated with the plugin settings `base` and the intent `doc` keeps, as a rating does.
fn rated_with(part: &str, base: Settings, doc: &Value) -> Rated {
    let src = source(doc);
    let s = apply(&src, base);
    let mut r = rate(&step(part), &s, &["Body1".into()], &[]).expect("rate");
    intent::add(&mut r, &src);
    r
}

#[test]
fn a_field_left_out_takes_the_shared_default() {
    let i = read(&json!({})).expect("defaults");
    assert_eq!(
        i,
        Intent {
            material: machinability::material::DEFAULT.into(),
            machine: DEFAULT_MACHINE.into(),
            finish_ra: machinability::finish::STANDARD_UM,
            tool_diameter: 2.0 * machinability::settings::DEFAULT_TOOL_MIN_RADIUS,
            stock: None,
        }
    );
    // A default intent rates exactly as the default settings do.
    let s = apply(&Source::Design(i), Settings::default());
    let d = Settings::default();
    assert_eq!(
        (
            s.material,
            s.directions,
            s.finish_ra,
            s.tool_min_radius,
            s.stock
        ),
        (
            d.material,
            d.directions,
            d.finish_ra,
            d.tool_min_radius,
            d.stock
        )
    );
}

#[test]
fn every_field_is_checked_and_named() {
    for (bad, says) in [
        (json!({"material": "unobtainium"}), "unobtainium"),
        (
            json!({"machine": "5axis"}),
            "machine `5axis`: give one of 3axis, 6, 3+2",
        ),
        (json!({"tool_diameter": 0}), "tool_diameter"),
        (json!({"tool_diameter": 201}), "tool_diameter"),
        (
            json!({"tool_diameter": "six"}),
            "tool_diameter: give a number",
        ),
        (json!({"finish": "2.5"}), "is not one of the choices"),
        (json!({"finish": "shiny"}), "finish 'shiny'"),
        (json!({"stock": [10, 20]}), "stock: give three numbers"),
        (
            json!({"stock": [10, 0, 5]}),
            "stock: give X, Y and Z above 0",
        ),
        (
            json!({"stock": "given", "stock_x": 10}),
            "stock: give X, Y and Z above 0",
        ),
        (json!("3axis"), "not an object"),
    ] {
        let e = read(&bad).expect_err(&bad.to_string());
        assert!(e.contains(says), "{bad}: {e}");
    }
    // The finish reads as the CLI's `--finish` does, and becomes its Ra choice.
    for (given, ra) in [
        (json!("standard"), 3.2),
        (json!("1.6"), 1.6),
        (json!(0.8), 0.8),
        (json!("63uin"), 1.6),
    ] {
        let i = read(&json!({ "finish": given })).expect("finish");
        assert_eq!(i.finish_ra, ra, "{given}");
    }
    // The stock as the design keeps it, or as the dialog gives it.
    let kept = read(&json!({"stock": [100, 60, 30]})).expect("kept");
    let dialog = read(&json!({"stock": "given", "stock_x": 100, "stock_y": 60, "stock_z": 30}))
        .expect("dialog");
    assert_eq!(kept.stock, Some([100.0, 60.0, 30.0]));
    assert_eq!(kept, dialog);
    let none = read(&json!({"stock": "none", "stock_x": 100})).expect("none");
    assert_eq!(none.stock, None);
}

#[test]
fn every_machine_is_a_choice_of_tool_directions() {
    for (id, words) in MACHINES {
        let d = machinability::settings::parse_directions(id).expect(id);
        let i = read(&json!({ "machine": id })).expect(id);
        assert_eq!(apply(&Source::Design(i), Settings::default()).directions, d);
        assert!(!words.is_empty() && intent::machine_words(id) == words);
    }
    // The web page reads the same machines from a dropped design (web/intent.js), in the same words.
    let page = std::fs::read_to_string(format!(
        "{}/../machinability-web/web/intent.js",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("web/intent.js");
    for (id, words) in MACHINES {
        assert!(page.contains(&format!("\"{id}\": \"{words}\",")), "{id}");
    }
    assert!(page.contains("plugins/machinability/data.json"));
    let ids: Vec<&str> = MACHINES.iter().map(|(id, _)| *id).collect();
    // The issue's three machines: 3-axis, 3+2 and 4-axis.
    for want in ["3axis", "3+2", "4axis-a"] {
        assert!(ids.contains(&want), "{want}");
    }
}

#[test]
fn the_document_is_written_only_when_the_intent_changes_and_keeps_the_requirement() {
    let i = read(&light()).expect("intent");
    let empty = Value::Null;
    let first = apply_change(&empty, Some(&i)).expect("a new intent is written");
    assert_eq!(first["intent"], intent::to_json(&i));
    // The same intent again: nothing to write, so no undo step.
    assert_eq!(apply_change(&first, Some(&i)), None);
    // The requirement of CamCraftLabs#398 stays as it is.
    let both = json!({"requirement": "score>=70", "intent": intent::to_json(&i)});
    let other = read(&hard()).expect("other");
    let changed = apply_change(&both, Some(&other)).expect("changed");
    assert_eq!(changed["requirement"], "score>=70");
    assert_eq!(changed["intent"]["material"], "titanium-6al4v");
    let removed = apply_change(&both, None).expect("removed");
    assert_eq!(removed, json!({"requirement": "score>=70"}));
    assert_eq!(apply_change(&removed, None), None);
    // `unset` asks for no intent; anything else is read.
    assert_eq!(change(&json!({"unset": true, "material": "x"})), Ok(None));
    assert_eq!(
        change(&json!({"unset": false})),
        Ok(Some(read(&json!({})).expect("d")))
    );
    assert!(change(&json!({"machine": "lathe"})).is_err());
}

#[test]
fn the_design_says_where_the_settings_come_from() {
    assert_eq!(source(&Value::Null), Source::Settings);
    assert_eq!(
        source(&json!({"requirement": "score>=70"})),
        Source::Settings
    );
    let kept = json!({"intent": intent::to_json(&read(&hard()).expect("hard"))});
    assert!(matches!(source(&kept), Source::Design(_)));
    let bad = source(&json!({"intent": {"machine": "lathe"}}));
    assert!(matches!(&bad, Source::Unreadable(why) if why.contains("lathe")));
    // An intent that does not read changes no setting, and the panel says so.
    let base = Settings {
        material: "steel-1018".into(),
        ..Settings::default()
    };
    assert_eq!(apply(&bad, base.clone()).material, "steel-1018");
    assert!(sentence(&bad).contains("does not read"));
    assert!(sentence(&Source::Settings).starts_with("No intent in the design"));
}

/// The intent's five fields win; the settings it does not have stay the plugin's.
#[test]
fn the_intent_wins_over_the_plugin_settings() {
    let base = Settings {
        material: "steel-1018".into(),
        tool_min_radius: 0.5,
        stock: Some([10.0, 10.0, 10.0]),
        travel: Some([500.0, 400.0, 300.0]),
        coolant: machinability::coolant::parse("mist").expect("mist"),
        ..Settings::default()
    };
    let i = read(
        &json!({"material": "titanium-6al4v", "machine": "3+2", "finish": "1.6",
                         "tool_diameter": 8}),
    )
    .expect("intent");
    let s = apply(&Source::Design(i), base.clone());
    assert_eq!(s.material, "titanium-6al4v");
    assert_eq!(
        s.directions,
        machinability::settings::parse_directions("3+2").expect("3+2")
    );
    assert_eq!(s.finish_ra, 1.6);
    assert_eq!(s.tool_min_radius, 4.0);
    assert_eq!(s.stock, None, "the intent gives no stock");
    assert_eq!(s.travel, base.travel);
    assert_eq!(s.coolant, base.coolant);
    // Without an intent the settings are as they were.
    let same = apply(&Source::Settings, base.clone());
    assert_eq!((same.material, same.stock), (base.material, base.stock));
}

/// Done means "a package test that rates the same part under two intents": the same rating
/// natively, with the values the CI cases expect.
#[test]
fn the_same_part_rates_differently_under_two_intents() {
    let doc = |v: Value| json!({"intent": intent::to_json(&read(&v).expect("intent"))});
    let a = rated_with("clean", Settings::default(), &doc(light()));
    assert_eq!(a.reply["score"], 100.0);
    assert_eq!(a.reply["verdict"], "easy");
    assert_eq!(a.reply["material"], "aluminum-6061");
    assert_eq!(a.reply["rules"], json!({}));
    let b = rated_with("clean", Settings::default(), &doc(hard()));
    assert_eq!(b.reply["verdict"], "hard");
    assert_eq!(b.reply["material"], "titanium-6al4v");
    assert_eq!(
        b.reply["rules"],
        json!({"MACH-FINISH": 1, "MACH-MATERIAL": 1, "MACH-SMALL-RADIUS": 1})
    );
    assert_eq!(b.reply["finding_count"], 3);
    assert!(b.reply["score"].as_f64().expect("score") < 60.0);
    // The reply says the settings came from the design, with its intent.
    assert_eq!(
        b.reply["intent"],
        json!({"source": "design", "material": "titanium-6al4v", "machine": "3axis",
               "finish_ra": 0.8, "tool_diameter": 12.0, "stock": null})
    );
    // The same plugin settings without an intent rate as the settings say.
    let c = rated_with("clean", Settings::default(), &Value::Null);
    assert_eq!(c.reply["intent"], json!({"source": "settings"}));
    assert_eq!(c.reply["material"], "aluminum-6061");
}

#[test]
fn the_panel_shows_the_intent_under_the_score_above_the_requirement() {
    let doc = json!({"intent": intent::to_json(&read(&hard()).expect("hard"))});
    let src = source(&doc);
    let s = apply(&src, Settings::default());
    let mut r = rate(&step("clean"), &s, &["Body1".into()], &[]).expect("rate");
    machinability_plugin::requirement::add(&mut r, Some("score>=70"));
    intent::add(&mut r, &src);
    let rating = &r.model.rating;
    assert!(rating[0].starts_with("Failed. Score 57"), "{rating:?}");
    let joined = rating[1..].join(" ");
    assert!(
        joined.starts_with(
            "Intent of the design: Titanium Ti-6Al-4V, 3-axis, Ra 0.8 µm (32 µin), 12 mm tool, no stock size."
        ),
        "{joined}"
    );
    let at_intent = joined.find("Intent of").expect("intent");
    let at_req = joined.find("Requirement failed").expect("requirement");
    assert!(at_intent < at_req, "{joined}");
    // Every row fits the panel.
    for row in rating {
        assert!(
            row.chars().count() <= machinability_plugin::panel::WIDTH || row == &rating[0],
            "{row}"
        );
    }
    // The panel's cells carry it too (what a click draws again).
    let cells = format!("{:?}", r.cells);
    assert!(cells.contains("Intent of the design: Titanium"), "{cells}");
    // From the plugin settings: one short sentence that says so.
    let mut plain = rate(&step("clean"), &Settings::default(), &["Body1".into()], &[]).expect("r");
    intent::add(&mut plain, &Source::Settings);
    assert!(plain.model.rating[1].starts_with("No intent in the design"));
}

#[test]
fn edit_intent_opens_the_design_intent_or_the_plugin_settings() {
    let i = read(
        &json!({"material": "steel-1018", "machine": "4axis-b-reclamp", "finish": "0.4",
                         "tool_diameter": 3.175, "stock": [90, 50, 25]}),
    )
    .expect("intent");
    let v = dialog(
        &Source::Design(i.clone()),
        &json!({"material": "brass-360"}),
    );
    assert_eq!(
        v,
        json!({"material": "steel-1018", "machine": "4axis-b-reclamp", "finish": "0.4",
               "tool_diameter": 3.175, "stock": "given", "stock_x": 90.0, "stock_y": 50.0,
               "stock_z": 25.0})
    );
    // What the dialog opens with reads back as the same intent (OK without a change).
    assert_eq!(read(&v).expect("round trip"), i);
    // No intent: the saved settings are the first intent, so keeping it changes no result.
    let saved = json!({"material": "steel-1018", "directions": "3+2", "tool_min_radius": 2.5,
                       "stock": "given", "stock_x": 80, "stock_y": 40, "stock_z": 20});
    let first = dialog(&Source::Settings, &saved);
    assert_eq!(first["material"], "steel-1018");
    assert_eq!(first["machine"], "3+2");
    assert_eq!(first["tool_diameter"], 5.0);
    assert_eq!(first["finish"], "3.2");
    assert_eq!(first["stock_x"], 80.0);
    let s = machinability_plugin::options::settings(&saved).expect("settings");
    let as_intent = apply(&Source::Design(read(&first).expect("first")), s.clone());
    assert_eq!(
        (
            as_intent.material,
            as_intent.directions,
            as_intent.tool_min_radius,
            as_intent.stock
        ),
        (s.material, s.directions, s.tool_min_radius, s.stock)
    );
    // Nothing saved: the defaults.
    assert_eq!(
        read(&dialog(&Source::Settings, &json!({}))),
        read(&json!({}))
    );
}

#[test]
fn the_dialog_offers_every_material_finish_and_machine() {
    let sc = schema().expect("schema");
    let p = &sc["properties"];
    let consts = |k: &str| -> Vec<String> {
        p[k]["oneOf"]
            .as_array()
            .expect(k)
            .iter()
            .map(|o| o["const"].as_str().expect("const").to_string())
            .collect()
    };
    assert_eq!(
        consts("material"),
        machinability::material::ids().expect("ids")
    );
    let ids: Vec<String> = MACHINES.iter().map(|(id, _)| id.to_string()).collect();
    assert_eq!(consts("machine"), ids);
    for f in consts("finish") {
        let i = read(&json!({ "finish": f })).expect(&f);
        assert_eq!(i.finish_ra.to_string(), f);
    }
    assert_eq!(
        consts("finish").len(),
        machinability::finish::grades().expect("grades").len()
    );
    // Every default reads as the default intent.
    let defaults: serde_json::Map<String, Value> = p
        .as_object()
        .expect("props")
        .iter()
        .map(|(k, v)| (k.clone(), v["default"].clone()))
        .collect();
    assert_eq!(read(&Value::Object(defaults)), read(&json!({})));
    let keys: Vec<&String> = p.as_object().expect("props").keys().collect();
    assert_eq!(
        keys,
        [
            "finish",
            "machine",
            "material",
            "stock",
            "stock_x",
            "stock_y",
            "stock_z",
            "tool_diameter",
            "unset"
        ]
    );
    assert_eq!(
        p["stock_x"]["x-solidcraft-visible-when"],
        json!({"field": "stock", "eq": "given"})
    );
}

/// `intent` keeps the intent and rates (an edit and a job, one undo step); `intent-edit` only
/// opens the dialog, from the ribbon (**Intent**) and the panel's top row (**Edit intent**).
#[test]
fn the_manifest_has_both_entries_and_the_edit_button() {
    let m = manifest("1.2.3").expect("manifest");
    let entry = |n: &str| {
        m["runtime"]["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .find(|e| e["name"] == n)
            .cloned()
            .unwrap_or_else(|| panic!("no entry {n}"))
    };
    let set = entry(intent::ENTRY);
    assert_eq!(
        (&set["effect"], &set["job"], &set["model_group"]),
        (&json!("edit"), &json!(true), &json!(false))
    );
    assert_eq!(
        set["input_schema"]["properties"],
        schema().expect("schema")["properties"]
    );
    let edit = entry(intent::EDIT_ENTRY);
    assert_eq!(edit["effect"], "read");
    assert_eq!(
        edit["slots"],
        json!([{"kind": "ribbon", "name": "Inspect", "label": "Intent"}])
    );
    assert!(RIBBON_LABELS.contains(&(intent::EDIT_ENTRY, "Intent")));
    assert_eq!(
        TOP_BUTTONS.last(),
        Some(&(intent::EDIT_ENTRY, "Edit intent"))
    );
    // The intent is in the same design document as the requirement: no new format number.
    assert_eq!(m["runtime"]["data_format"], 1);
}
