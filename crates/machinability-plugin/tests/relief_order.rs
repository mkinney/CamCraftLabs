//! When the corner relief is not the first advice (CamCraftLabs#1332): the intent says that nothing
//! square goes in, or neither shape has room. The parts are those of relieve.rs.
//! Provenance: our own code.

mod relief_parts;

use machinability::brep::Brep;
use machinability::fix::SHARP_CORNER;
use machinability::geom::V;
use machinability::holefix::{Offer, offers};
use machinability::relief::{self, Options, Shape};
use machinability::squarefit::{goes_first, relief_advice};
use machinability::{Settings, analyze};
use machinability_plugin::intent::{self, Intent};
use relief_parts::{plan, start};
use serde_json::json;

/// The relief offers of `brep` under `s`, and whether the advice of each sharp corner has the
/// relief first.
fn rated(brep: &Brep, s: &Settings) -> (Vec<Offer>, Vec<bool>) {
    let a = analyze("part", brep, s).expect("analyze");
    let advice = relief_advice();
    let first: Vec<bool> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == SHARP_CORNER)
        .map(|f| goes_first(f, advice.as_deref()))
        .collect();
    let list = offers(brep, &a, s)
        .into_iter()
        .filter(|o| o.rule == SHARP_CORNER)
        .collect();
    (list, first)
}

/// `brep` stretched along its axes.
fn stretched(brep: &Brep, by: V) -> Brep {
    let to = |v: V| [v[0] * by[0], v[1] * by[1], v[2] * by[2]];
    let mut out = brep.clone();
    out.volume *= by[0] * by[1] * by[2];
    for f in &mut out.faces {
        // Each face is square to an axis: its area grows by the two other factors.
        let k = (0..3).find(|k| f.normal[*k].abs() > 0.999).expect("axis");
        f.area *= by[(k + 1) % 3] * by[(k + 2) % 3];
        f.origin = f.origin.map(to);
        f.vertices.iter_mut().for_each(|v| *v = to(*v));
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (to(e.a), to(e.b), to(e.mid));
    }
    out
}

/// "no" is an answer, not the same as no answer.
#[test]
fn nothing_square_keeps_the_round_first() {
    let small = Settings {
        tool_min_radius: 0.9,
        ..Settings::default()
    };
    for (name, s) in [
        // A body that fits, a key in its pocket, and a pocket deeper than the smallest tool.
        ("open_slot", Settings::default()),
        ("square_key", Settings::default()),
        ("turned", small),
    ] {
        let brep = start(name).brep;
        for (told, want) in [(None, true), (Some(true), true), (Some(false), false)] {
            let s = Settings {
                square_fit: told,
                ..s.clone()
            };
            let (list, first) = rated(&brep, &s);
            assert!(!first.is_empty(), "{name}");
            assert!(
                first.iter().all(|f| *f == want),
                "{name} {told:?}: {first:?}"
            );
            assert!(list.iter().all(|o| o.first == want), "{name} {told:?}");
            // The relief is still offered.
            assert!(list.iter().any(|o| o.ok), "{name} {told:?}");
        }
    }
}

#[test]
fn the_intent_no_reaches_the_settings_and_its_reply_stays_true_or_false() {
    let no = Intent {
        square_fit: Some(false),
        ..Intent::default()
    };
    let (s, used) = intent::settings(&json!({}), Some(&no)).expect("settings");
    assert_eq!(s.square_fit, Some(false));
    assert_eq!(used["square_fit"], false);
    assert_eq!(used["from"]["square_fit"], "design");
    let (s, used) = intent::settings(&json!({}), None).expect("settings");
    assert_eq!(s.square_fit, None);
    assert_eq!(used["square_fit"], false);
    assert_eq!(used["from"]["square_fit"], "settings");
}

/// A closed pocket 20 x 4 mm and 28 mm deep: deeper than the smallest tool reaches, and too narrow
/// for either relief.
#[test]
fn a_relief_without_room_is_not_the_first_advice() {
    let p = start("near_wall");
    let narrow = stretched(&p.brep, [1.0, 0.2, 3.5]);
    for told in [None, Some(true)] {
        let s = Settings {
            square_fit: told,
            ..Settings::default()
        };
        let (list, first) = rated(&narrow, &s);
        assert_eq!((list.len(), first.len()), (8, 4), "{told:?}");
        assert!(list.iter().all(|o| !o.ok && !o.first), "{list:?}");
        assert!(first.iter().all(|f| !f), "{told:?}: {first:?}");
    }
    // As deep, and as wide as it was: there is room, and the relief is first.
    let deep = stretched(&p.brep, [1.0, 1.0, 3.5]);
    let (list, first) = rated(&deep, &Settings::default());
    assert_eq!(first.len(), 4);
    for (k, first) in first.iter().enumerate() {
        let ok = list[2 * k..2 * k + 2].iter().any(|o| o.ok);
        assert_eq!(*first, ok, "corner {k}: {list:?}");
    }
    assert!(first.iter().any(|f| *f), "{list:?}");
}

/// The stored parts of the check in `dir` and the folders below it.
fn stored(dir: &std::path::Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("read").flatten() {
        let path = entry.path();
        let name = path.to_string_lossy().into_owned();
        if path.is_dir() {
            stored(&path, out);
        } else if name.ends_with(".brep.json") {
            out.push(name);
        }
    }
}

/// On every stored part, when something square goes in: the relief is the first advice of a corner
/// exactly where one of its two shapes can be done.
fn the_first_advice_can_be_done(material: &str) {
    let mut parts = Vec::new();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/machinability");
    stored(root.as_ref(), &mut parts);
    let s = Settings {
        square_fit: Some(true),
        material: material.into(),
        ..Settings::default()
    };
    let (mut with, mut without) = (0, 0);
    for name in parts {
        let brep = machinability::reader::load(&name).expect("load");
        let (list, first) = rated(&brep, &s);
        assert_eq!(list.len(), 2 * first.len(), "{name}");
        for (two, first) in list.chunks(2).zip(first) {
            assert_eq!(two[0].finding, two[1].finding, "{name}");
            assert_eq!(first, two.iter().any(|o| o.ok), "{name}: {two:?}");
            *(if first { &mut with } else { &mut without }) += 1;
        }
    }
    println!("{material}: {with} corners with room, {without} without");
    assert!(with > 20 && without > 20, "{with} and {without}");
}

#[test]
fn the_first_advice_can_be_done_in_aluminium() {
    the_first_advice_can_be_done("aluminum-6061");
}

/// Titanium needs a thicker wall: its factor counts once, as in the offers.
#[test]
fn the_first_advice_can_be_done_in_titanium() {
    the_first_advice_can_be_done("titanium-6al4v");
}

/// The same between the limit of the material and its factor taken twice: parts of many sizes.
#[test]
fn the_wall_factor_of_the_material_counts_once() {
    for name in ["near_wall", "open_slot"] {
        let p = start(name);
        for material in ["titanium-6al4v", "acetal", "softwood"] {
            let s = Settings {
                square_fit: Some(true),
                material: material.into(),
                ..Settings::default()
            };
            for by in [[0.7, 0.6, 0.6], [0.7, 0.7, 0.6], [1.0, 0.8, 1.0], [1.2; 3]] {
                let (list, first) = rated(&stretched(&p.brep, by), &s);
                assert_eq!(list.len(), 2 * first.len(), "{name} {material} {by:?}");
                for (two, first) in list.chunks(2).zip(first) {
                    let ok = two.iter().any(|o| o.ok);
                    assert_eq!(first, ok, "{name} {material} {by:?}: {two:?}");
                }
            }
        }
    }
}

/// A typing error in a seal face is said, and leaves no face without its protection.
#[test]
fn a_seal_face_that_the_part_does_not_have_is_refused() {
    let mut p = start("turned");
    let last = p.brep.faces.len() - 1;
    let o = Options::new(Shape::Diagonal);
    p.s.seal_faces = vec![last];
    assert_eq!(plan(&p, o).reliefs.len() + plan(&p, o).left.len(), 4);
    for bad in [last + 1, 999] {
        p.s.seal_faces = vec![last, bad];
        let pick = machinability::fix::Pick::All;
        let e = relief::plan(&p.brep, &p.before, &pick, &o, &p.s).expect_err("refused");
        assert_eq!(e, format!("seal_faces: the part has no face {bad}"));
    }
}
