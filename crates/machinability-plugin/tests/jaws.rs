//! The Show jaws entry of the plugin (CamCraftLabs#1085): the setup and the jaw kind it picks,
//! the refusals in words, the status line and the reply. The geometry itself is tested in the
//! machinability crate (crates/machinability/tests/jaws.rs).

use machinability::Analysis;
use machinability::jaws::{JawType, Sizes};
use machinability::settings::Settings;
use machinability::text::with_language;
use machinability_plugin::intent::{self, Intent};
use machinability_plugin::jaws::{draw, drawn, kind_word, pick, reply, status};
use machinability_plugin::panel::{STATUS_ROWS, rows_of};
use machinability_plugin::text::{CATALOGS, t};
use serde_json::json;

fn part(name: &str) -> (machinability::brep::Brep, Analysis) {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let s = Settings::default();
    let (brep, analysis) = machinability::analyze_with_brep(&path, &s).expect("analyze");
    (brep, analysis)
}

fn sizes() -> Sizes {
    Sizes::load().expect("the 4 in jaw sizes")
}

/// The bent sheet part of CamCraftLabs#641, analysed with the given approach directions.
fn sheet_holes(directions: &str) -> Analysis {
    let s = Settings {
        directions: machinability::settings::parse_directions(directions).expect("directions"),
        ..Default::default()
    };
    let path = format!(
        "{}/../../data/machinability/parts/sheet_holes_bad.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    machinability::analyze_with_brep(&path, &s)
        .expect("analyze")
        .1
}

#[test]
fn the_settings_of_the_rating_decide_the_jaws() {
    // CamCraftLabs#1273: on this part the plan has no pair of faces for plain jaws with top
    // only — the ways to hold name soft jaws on its top setup (#1294) — but plain jaws on its
    // right with six sides, so the button must use the settings the rating uses: the design's
    // intent over the plugin's settings, the merge of `rate` (CamCraftLabs#395).
    let top = sheet_holes("3axis");
    assert_eq!(pick(&top, &json!({})), Ok((0, JawType::Soft)));
    let six = sheet_holes("6");
    assert_eq!(pick(&six, &json!({})), Ok((2, JawType::Plain)));
    assert_eq!(six.setup_plan[2].side, "right");

    // The settings say six sides, the design's intent says top only: the intent wins, as it
    // does for the rating. The button picks the soft jaws of the top setup and refuses to draw
    // them: the two sides they would press on, faces 1 and 24, share no length along the jaws.
    let kept = Intent {
        machine: Some("3axis".to_string()),
        ..Default::default()
    };
    let (s, _) = intent::settings(&json!({"directions": "6"}), Some(&kept)).expect("settings");
    let path = format!(
        "{}/../../data/machinability/parts/sheet_holes_bad.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let (brep, a) = machinability::analyze_with_brep(&path, &s).expect("analyze");
    assert_eq!(pick(&a, &json!({})), Ok((0, JawType::Soft)));
    match draw(&brep, 0, JawType::Soft, &s, &sizes(), &a) {
        Ok(j) => panic!("jaws that turn the part: {:?}, {}", j.faces, j.grip_length),
        Err(e) => assert_eq!(e, t("error.jaws.nooutline")),
    }

    // The settings say top only, the design's intent says six sides: the button draws the
    // jaws of the rating's plan, not of the settings.
    let kept = Intent {
        machine: Some("6".to_string()),
        ..Default::default()
    };
    let (s, _) = intent::settings(&json!({"directions": "3axis"}), Some(&kept)).expect("settings");
    let (_, a) = machinability::analyze_with_brep(&path, &s).expect("analyze");
    assert_eq!(pick(&a, &json!({})), Ok((2, JawType::Plain)));
}

#[test]
fn the_button_suggests_the_first_pair_of_jaws() {
    // The clean block: the plan's first setup, and the vise is the first way that is a pair.
    let (_, a) = part("plain_block");
    assert_eq!(pick(&a, &json!({})), Ok((0, JawType::Plain)));
    // A script may ask for another kind on the same setup.
    assert_eq!(pick(&a, &json!({"jaws": "step"})), Ok((0, JawType::Step)));
    assert_eq!(pick(&a, &json!({"jaws": "V"})), Ok((0, JawType::V)));
    // The round bar stands in its V: the chuck is no pair of jaws, the V is.
    let (_, round) = part("round_bar");
    assert_eq!(pick(&round, &json!({})), Ok((0, JawType::V)));
    // A null field is no ask: the suggestion fills it. An empty setup is a wrong ask.
    assert_eq!(
        pick(&a, &json!({"setup": null, "jaws": null})),
        Ok((0, JawType::Plain))
    );
    assert!(pick(&a, &json!({"setup": ""})).is_err());
}

/// `no_clamp` with every face cut, the stock faces too: a top and a bottom setup, and the ways
/// to hold name soft jaws on the bottom one (as tests/hold_ways.rs of the machinability crate).
fn no_clamp_six() -> (machinability::brep::Brep, Analysis) {
    let s = Settings {
        directions: machinability::settings::six_axes(),
        machine_stock_faces: true,
        ..Settings::default()
    };
    let path = format!(
        "{}/../../data/machinability/parts/no_clamp.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    machinability::analyze_with_brep(&path, &s).expect("analyze")
}

#[test]
fn the_button_draws_soft_jaws_when_the_ways_name_them() {
    // CamCraftLabs#1294: a part with no pair of parallel faces; the ways to hold name soft jaws
    // on the bottom setup, and the button draws them without a `jaws` field.
    let (brep, a) = no_clamp_six();
    assert_eq!(pick(&a, &json!({})), Ok((1, JawType::Soft)));
    // A script may ask for the kind on any setup.
    let (_, block) = part("plain_block");
    assert_eq!(
        pick(&block, &json!({"jaws": "soft"})),
        Ok((0, JawType::Soft))
    );
    let s = Settings::default();
    let jaws = draw(&brep, 1, JawType::Soft, &s, &sizes(), &a).expect("the soft jaws fit");
    assert_eq!(jaws.kind, JawType::Soft);
    assert!(!jaws.faces.is_empty(), "the faces the jaws press on");
    assert!(machinability::jaws::overlap(&brep, &jaws).is_none());
    let line = status(&jaws);
    assert!(line.starts_with("soft jaws drawn on "), "{line}");
    let blanks = "blanks that the shop still has to mill to the shape of the part;";
    assert!(line.contains(blanks), "{line}");
    // The panel shows the whole line, in every language.
    for (tag, _) in CATALOGS.others.iter().chain(&[("en", CATALOGS.english)]) {
        let line = with_language(tag, || status(&jaws));
        let rows = rows_of(&line, STATUS_ROWS + 1).len();
        assert!(rows <= STATUS_ROWS, "{tag}: {rows} rows: {line}");
    }
    assert_eq!(kind_word(JawType::Soft), "soft");
}

#[test]
fn a_named_setup_closes_on_its_side() {
    let (_, a) = part("plain_block");
    let side = a.setup_plan[0].side.clone();
    assert_eq!(pick(&a, &json!({"setup": &side})), Ok((0, JawType::Plain)));
    // An upper-case side is the same side.
    let upper = side.to_uppercase();
    assert_eq!(pick(&a, &json!({"setup": upper})), Ok((0, JawType::Plain)));
}

#[test]
fn a_bad_ask_is_refused_in_words() {
    let (_, a) = part("plain_block");
    match pick(&a, &json!({"jaws": "magnetic"})) {
        Err(e) => assert!(
            e.contains("jaws") && e.contains(t("error.jaws.badtype")),
            "{e}"
        ),
        Ok(v) => panic!("magnetic jaws: {v:?}"),
    }
    match pick(&a, &json!({"setup": "bottom-ish"})) {
        Err(e) => assert!(
            e.contains("bottom-ish")
                && e.contains(&t("error.jaws.badsetup").replace("{setup}", "bottom-ish")),
            "{e}"
        ),
        Ok(v) => panic!("a setup below the part: {v:?}"),
    }
    match pick(&a, &json!({"setup": 3})) {
        Err(e) => assert!(e.contains(t("error.jaws.badsetup_text")), "{e}"),
        Ok(v) => panic!("a number as a side: {v:?}"),
    }
    // A part whose ways to hold are no pair of jaws: the panel lists them, the entry refuses.
    let (_, none) = part("no_clamp");
    if none
        .hold_ways
        .iter()
        .flatten()
        .all(|w| JawType::of_way(&w.id).is_none())
    {
        match pick(&none, &json!({})) {
            Err(e) => assert_eq!(e, t("error.jaws.noway")),
            Ok(v) => panic!("jaws where none fit: {v:?}"),
        }
    }
}

#[test]
fn the_drawn_jaws_clear_the_part_and_say_what_they_cover() {
    let s = Settings::default();
    let (brep, a) = part("plain_block");
    let jaws = draw(&brep, 0, JawType::Plain, &s, &sizes(), &a).expect("the jaws fit");
    assert_eq!(jaws.kind, JawType::Plain);
    assert_eq!(jaws.faces.len(), 2, "the two held faces");
    assert!(machinability::jaws::overlap(&brep, &jaws).is_none());
    let line = status(&jaws);
    assert!(line.starts_with("plain jaws drawn on "), "{line}");
    assert!(
        line.contains(&format!(
            "faces {}",
            jaws.faces
                .iter()
                .map(|f| f.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
        "{line}"
    );
    assert!(
        line.ends_with(&format!(
            "grip {} mm high, {} mm long.",
            format_mm(jaws.grip_height),
            format_mm(jaws.grip_length)
        )),
        "{line}"
    );
}

/// A number in words as `format_mm` in jaws.rs writes it.
fn format_mm(x: f64) -> String {
    let s = format!("{x:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[test]
fn the_v_jaws_refuse_a_part_that_is_not_round_stock() {
    let s = Settings::default();
    let (brep, a) = part("plain_block");
    match draw(&brep, 0, JawType::V, &s, &sizes(), &a) {
        Ok(_) => panic!("the V jaws fit a block"),
        Err(e) => assert_eq!(e, t("error.jaws.noround")),
    }
}

#[test]
fn the_reply_names_the_bodies_and_the_grip() {
    let s = Settings::default();
    let (brep, a) = part("plain_block");
    let jaws = draw(&brep, 0, JawType::Plain, &s, &sizes(), &a).expect("the jaws fit");
    let names = vec![
        "Fixture: fixed jaw".to_string(),
        "Fixture: movable jaw".to_string(),
    ];
    let line = status(&jaws);
    let r = reply(&jaws, &names, &line);
    assert_eq!(r["jaws"]["kind"], json!("plain"));
    assert_eq!(r["jaws"]["side"], json!(jaws.side));
    assert_eq!(r["jaws"]["faces"], json!(jaws.faces));
    assert_eq!(r["jaws"]["bodies"], json!(names));
    assert_eq!(r["status"], json!(line));
    assert_eq!(kind_word(JawType::Step), "step");
    assert_eq!(kind_word(JawType::V), "V");
}

/// The boxes that cut the V groove are in the names of the run, but no longer in the design.
#[test]
fn the_reply_of_the_v_jaws_names_the_two_jaws_only() {
    let s = Settings::default();
    let (brep, a) = part("round_bar");
    let jaws = draw(&brep, 0, JawType::V, &s, &sizes(), &a).expect("the jaws fit");
    let given = [
        ("Fixture: fixed jaw", "Fixture: fixed jaw (2)"),
        ("Fixture: V jaw", "Fixture: V jaw"),
        ("Fixture: V jaw wedge 1", "Fixture: V jaw wedge 1"),
        ("Fixture: V jaw wedge 2", "Fixture: V jaw wedge 2"),
    ];
    let names = given.map(|(a, b)| (a.to_string(), b.to_string())).into();
    assert_eq!(
        drawn(&jaws, &names),
        ["Fixture: fixed jaw (2)", "Fixture: V jaw"]
    );
}

#[test]
fn a_part_wider_than_the_vise_is_refused_in_words() {
    let (brep, a) = part("plain_block");
    let s = Settings {
        vise_width: 30.0,
        ..Settings::default()
    };
    match draw(&brep, 0, JawType::Plain, &s, &sizes(), &a) {
        Ok(_) => panic!("the vise opens 30 mm"),
        Err(e) => assert!(e.contains("40 mm") && e.contains("30 mm"), "{e}"),
    }
}
