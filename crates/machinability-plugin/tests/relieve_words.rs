//! Corner relief (CamCraftLabs#1285): the words of the dialog, what the reply and the panel say,
//! and which of the two fixes is offered first.

mod relief_parts;

use machinability::Settings;
use machinability::fix::SHARP_CORNER;
use machinability::relief::{self, Options, Shape, Wall};
use machinability_plugin::relieve::{self, MOST};
use relief_parts::{plan, start, step};
use serde_json::{Value, json};

#[test]
fn the_dialog_takes_the_words_of_the_cli() {
    let read = |v: Value| relieve::options(&v, None);
    for round in [
        json!({}),
        json!({"shape": "round"}),
        json!({"shape": "", "wall": ""}),
    ] {
        assert_eq!(read(round), Ok(None));
    }
    let got = read(json!({"shape": "side", "wall": "long", "radius": 2})).expect("reads");
    let want = Options {
        shape: Shape::Side,
        wall: Wall::Long,
        radius: Some(2.0),
    };
    assert_eq!(got, Some(want));
    // 0 is the default radius, and a face is given by its number.
    let got = read(json!({"shape": "side", "wall": 7, "radius": 0})).expect("reads");
    assert_eq!(got.map(|o| (o.wall, o.radius)), Some((Wall::Face(7), None)));
    let fixed = relieve::options(&json!({"shape": "round"}), Some(Shape::Diagonal));
    assert_eq!(fixed, Ok(Some(Options::new(Shape::Diagonal))));
    for (bad, field, want) in [
        (
            json!({"shape": "square"}),
            "shape",
            "the shape is round, diagonal or side",
        ),
        (
            json!({"shape": "diagonal", "wall": "short"}),
            "wall",
            "goes with the shape side only",
        ),
        (
            json!({"shape": "side", "wall": "left"}),
            "wall",
            "the wall is short, long",
        ),
        (json!({"shape": "side", "wall": []}), "wall", "wall"),
        (json!({"shape": "side", "radius": -1}), "radius", "radius"),
        (json!({"shape": 3.5e300}), "shape", "the shape is"),
        (json!({"shape": []}), "shape", "shape"),
    ] {
        let (of, e) = read(bad.clone()).expect_err("refused");
        assert_eq!(of, field, "{bad}: {e}");
        assert!(e.contains(want), "{bad}: {e}");
    }
}

#[test]
fn the_reply_and_the_status_name_what_was_left() {
    let p = start("near_wall");
    let o = Options {
        wall: Wall::Long,
        ..Options::new(Shape::Side)
    };
    let got = plan(&p, o);
    let (reply, status) = relieve::refusal(&got.left, Shape::Side);
    assert_eq!(reply["applied"], false);
    assert!(
        status.starts_with("Relieved none of the 2 corner(s): finding "),
        "{status}"
    );
    assert!(status.ends_with("The design is as it was."), "{status}");
    // The outcome of a whole relief, with one corner put aside.
    let mut all = plan(&p, Options::new(Shape::Diagonal));
    let done = relieve::check(&p, &all.reliefs, &step("near_wall-diagonal")).expect("check");
    let status = relieve::status(&done, &all);
    assert!(
        status.starts_with("Relieved 4 corners with R3.90. Score "),
        "{status}"
    );
    all.left = got.left[..1].to_vec();
    let v = relieve::reply(&done, &all, Shape::Diagonal);
    assert_eq!(
        (&v["applied"], &v["shape"]),
        (&json!(true), &json!("diagonal"))
    );
    assert_eq!(v["refused"].as_array().map(Vec::len), Some(1));
    assert_eq!(v["reliefs"].as_array().map(Vec::len), Some(4));
    let status = v["status"].as_str().expect("status");
    assert!(
        status.contains("1 corner is as it was: finding "),
        "{status}"
    );
}

#[test]
fn one_call_relieves_only_so_many_corners() {
    let p = start("turned");
    let mut got = plan(&p, Options::new(Shape::Diagonal));
    let one = got.reliefs[0].clone();
    got.reliefs = (1..=MOST + 2)
        .map(|number| relief::Relief {
            number,
            ..one.clone()
        })
        .collect();
    relieve::cap(&mut got);
    assert_eq!((got.reliefs.len(), got.left.len()), (MOST, 2));
    assert!(got.left[0].why.contains("run it again for the rest"));
}

/// The first offer of the sharp corners of `name` under `s`: its panel lines and its fix calls.
fn offered(name: &str, s: &Settings) -> (Vec<String>, Value) {
    let r = machinability_plugin::rate(&step(name), s, &[name.into()], &[]).expect("rate");
    let f = r.reply["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|f| f["rule_id"] == SHARP_CORNER)
        .expect("a sharp corner")
        .clone();
    let mut saved = machinability_plugin::list::Saved::new(r.model.clone(), "");
    saved.chosen = f["row"].as_str().map(String::from);
    let lines = machinability_plugin::fixarea::chosen(&saved);
    (lines, f["fix_calls"].clone())
}

#[test]
fn the_round_comes_first_for_a_plain_pocket_and_the_relief_where_a_square_part_goes_in() {
    let s = Settings::default();
    let square = Settings {
        square_fit: Some(true),
        ..s.clone()
    };
    // The pocket is 8 mm deep: more than 4 x a 1.8 mm tool.
    let small = Settings {
        tool_min_radius: 0.9,
        ..s.clone()
    };
    for (name, s, relief_first) in [
        ("turned", &s, false),
        ("near_wall", &s, false),
        // The slot is as wide as the block is thick: two of them go into each other.
        ("open_slot", &s, true),
        ("turned", &square, true),
        ("turned", &small, true),
        ("square_key", &s, true),
        ("inch", &s, true),
    ] {
        let (lines, calls) = offered(name, s);
        assert_eq!(calls.as_array().map(Vec::len), Some(3), "{name}: {calls}");
        let first = calls[0]["entry"] == "fix-finding";
        assert_eq!(first, relief_first, "{name}: {calls}");
        let at = |needle: &str| lines.iter().position(|l| l.contains(needle));
        let (round, relief) = (at("rounds 1 corner"), at("Relieve the corners"));
        assert!(round.is_some() && relief.is_some(), "{name}: {lines:?}");
        assert_eq!(relief < round, relief_first, "{name}: {lines:?}");
        assert!(at("Relieve them when a square part goes in").is_some());
        assert!(
            lines
                .iter()
                .any(|l| l.contains("weakens a thin corner under load"))
        );
    }
}
