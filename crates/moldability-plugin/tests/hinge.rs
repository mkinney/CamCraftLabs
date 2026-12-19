//! A living hinge marked in the dialog (MOLD-HINGE, CamCraftLabs#626): which calls mark, the
//! check of the strips of tools/mold-parts/make_parts_hinge.py with the web's face picked, the
//! measurements against their limits in the panel and the reply, and a mark after an edit.

use machinability::brep::Brep;
use moldability_plugin::hinge::{mark, wanted, with_marks};
use moldability_plugin::options::{check_schema, settings, settings_to_save};
use moldability_plugin::pick::Pick;
use moldability_plugin::report::summary_lines;
use moldability_plugin::{Checked, check_marked, make_mold, read_step};
use serde_json::{Value, json};

fn step(name: &str) -> String {
    let path = format!(
        "{}/../../data/mold/test-parts/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A `model.faces` reply made from the part, as SolidCraft lists a body's faces.
fn model_faces(b: &Brep) -> Value {
    let one = |(i, f): (usize, &machinability::brep::Face)| {
        let normal = (f.kind == "plane").then_some(f.normal);
        json!({"index": i, "surface_type": f.kind, "area": f.area, "plane_normal": normal,
               "centroid": machinability_plugin::faces::centroid(f)})
    };
    json!({"faces": b.faces.iter().enumerate().map(one).collect::<Vec<_>>()})
}

fn face(index: usize) -> Value {
    json!({"type": "face", "body": "Strip", "index": index, "point": [0.0, 0.0, 0.0]})
}

/// The place in the face list of the flat floor of the groove.
fn web(b: &Brep) -> usize {
    let floor = |f: &machinability::brep::Face| {
        f.kind == "plane"
            && f.normal[1] > 0.99
            && f.vertices.iter().all(|v| (v[1] - 0.4).abs() < 1e-6)
    };
    b.faces.iter().position(floor).expect("web")
}

/// The marks that the component makes of the dialog values.
fn marks(values: &Value, reply: &Value) -> Result<Vec<Value>, String> {
    wanted(values)?.iter().map(|p| mark(p, reply)).collect()
}

/// The check as the component runs it: the dialog with the web picked, and `more` values.
fn run(name: &str, more: Value) -> Checked {
    let text = step(name);
    let b = read_step(&text).expect("step");
    let mut values = json!({"hinge": "pick", "hinge_faces": [face(web(&b))]});
    for (k, v) in more.as_object().expect("values") {
        values[k] = v.clone();
    }
    let reply = model_faces(&b);
    let m = marks(&values, &reply).expect("marks");
    let s = settings(&values).expect("settings");
    check_marked(&text, &s, &m, &["Strip".to_string()], &[reply]).expect("check")
}

fn summary(c: &Checked) -> String {
    summary_lines(&c.check, &["Strip".to_string()], 1).join(" ")
}

#[test]
fn a_picked_hinge_is_checked_and_its_measurements_are_in_the_panel() {
    let ok = run("hinge_ok", json!({}));
    for rule in ["MOLD-HINGE", "MOLD-WALL", "MOLD-THICK"] {
        assert!(ok.reply["rules"].get(rule).is_none(), "{}", ok.reply);
    }
    // A hinge that passes shows its measurements too.
    let text = summary(&ok);
    for part in [
        "Living hinge: Web: 0.40 mm (0.38 to 0.51 mm).",
        "Land: 1.50 mm (at least 1.20 mm).",
        "Shoulder radius: 0.50 mm (at least 0.38 mm).",
        "Gate distance: no gate set (at least 1.50 mm).",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert_eq!(ok.reply["hinges"][0][1]["measured"], "1.50 mm");

    let short = run("hinge_short", json!({}));
    assert_eq!(short.reply["rules"]["MOLD-HINGE"], 1);
    assert!(short.reply["rules"].get("MOLD-WALL").is_none());
    assert!(summary(&short).contains("Land: 0.80 mm (at least 1.20 mm)."));
    assert_eq!(
        run("hinge_sharp", json!({})).reply["rules"]["MOLD-HINGE"],
        1
    );
    assert_eq!(
        run("hinge_ok", json!({"material": "abs"})).reply["rules"]["MOLD-HINGE"],
        1
    );
}

#[test]
fn a_gate_point_of_the_dialog_is_measured_to_the_hinge() {
    let near = run("hinge_ok", json!({"gate_at": "1.6,0,30"}));
    assert_eq!(near.reply["rules"]["MOLD-HINGE"], 1, "{}", near.reply);
    assert!(summary(&near).contains("Gate distance: 0.94 mm (at least 1.50 mm)."));
    let far = run("hinge_ok", json!({"gate_at": "15,0,30"}));
    assert!(far.reply["rules"].get("MOLD-HINGE").is_none());
    // A gate on each panel: the weld line is in the hinge.
    let two = run("hinge_ok", json!({"gate_at": "-15,0,30; 15,0,30"}));
    assert_eq!(two.reply["rules"]["MOLD-HINGE"], 1);
    let e = settings(&json!({"gate_at": "here"})).expect_err("refused");
    assert!(e.starts_with("gate_at"), "{e}");
}

#[test]
fn an_unmarked_hinge_is_still_a_thin_wall() {
    let s = mold::Settings::default();
    let c = moldability_plugin::check(&step("hinge_ok"), &s, &["Strip".into()], &[]).expect("ok");
    assert_eq!(c.reply["rules"]["MOLD-WALL"], 1);
    assert_eq!(c.reply["hinges"], json!([]));
    assert!(!summary(&c).contains("hinge"));
}

#[test]
fn only_a_marked_hinge_is_looked_up() {
    for params in [
        json!({}),
        json!({"hinge": "none"}),
        json!({"hinge": null}),
        json!({"hinge_faces": []}),
    ] {
        assert_eq!(wanted(&params), Ok(Vec::new()), "{params}");
    }
    let two = wanted(&json!({"hinge_faces": [face(2), face(5)]})).expect("a script's call");
    assert_eq!(two.iter().map(|p| p.index).collect::<Vec<_>>(), [2, 5]);
    for params in [
        json!({"hinge": "pick"}),
        json!({"hinge": "pick", "hinge_faces": []}),
        json!({"hinge": "none", "hinge_faces": [face(0)]}),
        json!({"hinge": "auto"}),
        json!({"hinge_faces": [{"type": "edge", "body": "Strip", "index": 1}]}),
    ] {
        let e = wanted(&params).expect_err("refused");
        assert!(e.starts_with("hinge"), "{params}: {e}");
    }
}

#[test]
fn a_pick_that_is_not_the_flat_face_of_a_web_is_refused() {
    let b = read_step(&step("hinge_ok")).expect("step");
    let reply = model_faces(&b);
    let pick = |index| Pick::read(&face(index)).expect("pick");
    let round = b.faces.iter().position(|f| f.kind == "cylinder");
    let e = mark(&pick(round.expect("round")), &reply).expect_err("round");
    assert!(e.contains("not flat"), "{e}");
    let e = mark(&pick(999), &reply).expect_err("gone");
    assert!(e.contains("pick again"), "{e}");
}

#[test]
fn the_dialog_shows_the_picks_only_for_a_marked_hinge_and_saves_them() {
    let p = &check_schema().expect("schema")["properties"];
    assert_eq!(p["hinge"]["default"], "none");
    assert_eq!(
        p["hinge_faces"]["x-solidcraft-visible-when"],
        json!({"field": "hinge", "eq": "pick"})
    );
    let given = json!({"hinge": "pick", "hinge_faces": [face(3)], "gate_at": "1,2,3"});
    assert_eq!(settings_to_save(&given), Some(given.clone()));
}

#[test]
fn a_mark_finds_its_face_after_an_edit_and_never_takes_another() {
    let mut b = read_step(&step("hinge_ok")).expect("step");
    let at = web(&b);
    let id = b.faces[at].id;
    let values = json!({"hinge_faces": [face(at)]});
    let m = marks(&values, &model_faces(&b)).expect("marks");
    let hinges = |b: &Brep| with_marks(&mold::Settings::default(), b, &m).map(|s| s.hinges);
    // The faces come in another order.
    b.faces.reverse();
    assert_eq!(hinges(&b), Ok(vec![vec![id]]));
    // Rounder shoulders: the flat face of the web is narrower.
    let narrow = |b: &mut Brep, by: f64| {
        let f = b.faces.iter_mut().find(|f| f.id == id).expect("web");
        f.vertices.iter_mut().for_each(|v| v[0] *= by);
        f.area *= by;
    };
    narrow(&mut b, 0.5);
    assert_eq!(hinges(&b), Ok(vec![vec![id]]));
    // The hinge is gone: the check is refused, no other face is left out of the wall check.
    b.faces.retain(|f| f.id != id);
    let e = hinges(&b).expect_err("gone");
    assert!(e.contains("not in the design any more"), "{e}");
}

#[test]
fn a_hinge_mark_on_a_casting_is_refused() {
    let text = step("hinge_ok");
    let b = read_step(&text).expect("step");
    let values = json!({"process": "gravity-permanent", "material": "aluminium-a356",
                        "hinge_faces": [face(web(&b))]});
    let m = marks(&values, &model_faces(&b)).expect("marks");
    let s = settings(&values).expect("settings");
    let e = check_marked(&text, &s, &m, &["Strip".to_string()], &[])
        .err()
        .expect("refused");
    assert!(e.contains("injection"), "{e}");
}

#[test]
fn make_mold_checks_the_part_with_the_marked_hinge() {
    let text = step("hinge_ok");
    let b = read_step(&text).expect("step");
    let m = marks(&json!({"hinge_faces": [face(web(&b))]}), &model_faces(&b)).expect("marks");
    let s = settings(&json!({})).expect("settings");
    let bodies = ["Strip".to_string()];
    let plan = |m: &[Value]| {
        make_mold::plan_marked(&text, &s, m, (Some("tormach"), None), &bodies, &[])
            .expect("planned")
            .reply
    };
    assert_eq!(plan(&m)["hinges"].as_array().map(Vec::len), Some(1));
    assert!(plan(&m)["rules"].get("MOLD-WALL").is_none());
    assert_eq!(plan(&[])["rules"]["MOLD-WALL"], 1);
}
