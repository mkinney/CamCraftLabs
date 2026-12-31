//! The `check-mold` entry (CamCraftLabs#961): what a plugin that built a silicone mold asks, and
//! what it gets back, on made-up bodies with answers worked by hand.
//! Provenance: our own tests; the bodies are those of the `mold` crate's own tests.

#[path = "../../mold/tests/support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use machinability::brep::Brep;
use moldability_plugin::check_mold::{Wanted, check, missing, wanted};
use serde_json::json;
use std::collections::BTreeMap;

/// The master is 30 x 25 x 22 mm, with its lowest corner here, in a block of 60 x 50 x 30 mm
/// whose cavity is open at the top: walls of 10, 20, 12 and 13 mm, and 8 mm under the cavity.
const AT: P = [10.0, 12.0, 8.0];
const SIZE: P = [30.0, 25.0, 22.0];
const CAVITY: (P, P) = (AT, [40.0, 37.0, 31.0]);
const BLOCK: P = [60.0, 50.0, 30.0];

fn moved(mut b: Brep, by: P) -> Brep {
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = [p[0] + by[0], p[1] + by[1], p[2] + by[2]];
    }
    b
}

fn a_box(size: P, at: P) -> Brep {
    let mut b = moved(cut_box(size, &[]), at);
    b.faces.iter_mut().for_each(|f| f.kind = "plane".into());
    b
}

/// A tray round the block, 5 mm thick, open at the top: it comes off downward.
fn tray() -> Brep {
    let inside = ([5.0, 5.0, 5.0], [65.0, 55.0, 36.0]);
    moved(cut_box([70.0, 60.0, 35.0], &[inside]), [-5.0, -5.0, -5.0])
}

fn bodies() -> BTreeMap<String, Brep> {
    BTreeMap::from([
        ("Master".to_string(), a_box(SIZE, AT)),
        ("Skin".to_string(), cut_box(BLOCK, &[CAVITY])),
        ("Shell".to_string(), tray()),
        ("Part".to_string(), a_box(SIZE, AT)),
        // The part 2 % smaller in each length, from the same corner.
        ("Small part".to_string(), a_box(SIZE.map(|x| x / 1.02), AT)),
    ])
}

#[test]
fn the_parameters_name_the_bodies_of_the_mold() {
    let w = wanted(&json!({
        "master": "Master", "silicone": ["Skin"], "inserts": [],
        "shell": ["Shell"], "shell_pulls": ["-z"], "part": "Part", "shrink": 2.0,
    }))
    .expect("wanted");
    assert_eq!(w.master, "Master");
    assert_eq!(w.shell, [("Shell".to_string(), Some([0.0, 0.0, -1.0]))]);
    assert_eq!(w.part, Some(("Part".to_string(), 2.0)));
    assert_eq!(w.bodies(), ["Master", "Skin", "Shell", "Part"]);
    assert!(
        missing(&w.bodies(), &["Master".into(), "Skin".into()])
            .expect_err("gone")
            .contains("Shell")
    );
    for (wrong, word) in [
        (json!({}), "master"),
        (json!({"master": "M", "silicone": "Skin"}), "silicone"),
        (
            json!({"master": "M", "shell": ["A", "B"], "shell_pulls": ["+z"]}),
            "shell_pulls",
        ),
        (
            json!({"master": "M", "shell": ["A"], "shell_pulls": ["up"]}),
            "up",
        ),
        (json!({"master": "M", "part": "P"}), "go together"),
        (json!({"master": "M", "shrink": "x"}), "shrink"),
    ] {
        let e = wanted(&wrong).expect_err("refused");
        assert!(e.contains(word), "{e}");
    }
}

#[test]
fn the_reply_has_the_thinnest_silicone_the_scale_and_the_shell() {
    let w = Wanted {
        master: "Master".into(),
        silicone: vec!["Skin".into()],
        inserts: Vec::new(),
        shell: vec![("Shell".into(), Some([0.0, 0.0, -1.0]))],
        part: Some(("Small part".into(), 2.0)),
    };
    let reply = check(&w, &bodies()).expect("a reply");
    assert_eq!(reply["schema"], 1);
    assert_eq!(reply["checked"], true);
    // 8 mm of silicone under the cavity.
    let thinnest = reply["silicone"][0]["thinnest"]["mm"].as_f64().expect("mm");
    assert!((thinnest - 8.0).abs() < 1e-6, "{thinnest}");
    // The master is 1.02 times the part, as 2 % of shrinkage asks: no finding.
    let scale = reply["scale"]["by_volume"].as_f64().expect("scale");
    assert!((scale - 1.02).abs() < 1e-6, "{scale}");
    assert_eq!(reply["finding_count"], 0, "{}", reply["findings"]);
    assert_eq!(reply["rating"]["verdict"], "ready");
    // The tray comes straight off downward.
    assert_eq!(reply["shell"][0]["name"], "Shell");
    assert_eq!(reply["shell"][0]["chosen"], false);

    // The part at its full size beside a shrinkage of 2 %: the master was not scaled.
    let unscaled = Wanted {
        part: Some(("Part".into(), 2.0)),
        shell: Vec::new(),
        ..w.clone()
    };
    let reply = check(&unscaled, &bodies()).expect("a reply");
    assert_eq!(reply["findings"][0]["rule_id"], "RESIN-SCALE");
    assert_eq!(reply["shell"], serde_json::Value::Null);
    // A body that was not read is named.
    let gone = Wanted {
        master: "Nobody".into(),
        ..w
    };
    assert!(
        check(&gone, &bodies())
            .expect_err("no body")
            .contains("Nobody")
    );
}
