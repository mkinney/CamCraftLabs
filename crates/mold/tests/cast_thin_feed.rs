//! What a foundry teaches, part A point 5 (CamCraftLabs#1406): a thin section far from every feeder
//! can be padded thicker. It has a made-up part where it must speak and common parts where it must
//! be silent. It is a note: one founder's practice with no second source, so it takes no points.
//! Provenance: our own test parts; the source is named in the rule's file.

mod common;
#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::reader;
use mold::Settings;
use mold::score::Verdict;

const UP: P = [0.0, 0.0, 1.0];
const THIN_FEED: &str = "CAST-THIN-FEED";

fn found(part: &Brep, process: &str, material: &str, rule: &str) -> Vec<Finding> {
    let s = Settings {
        process: process.into(),
        material: material.into(),
        pull: UP,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

fn sand(part: &Brep, rule: &str) -> Vec<Finding> {
    found(part, "gravity-sand", "aluminium-a356", rule)
}

fn stored(path: &str) -> Brep {
    reader::load(&common::data(path)).expect("a stored part")
}

/// The plate 100 x 40 x 4 with a block 20 x 20 x 20 on it, from x = `bx`: the feeder stands on
/// the block, and the far end of the plate has no feeder of its own.
fn plate_with_block(bx: f64) -> Brep {
    cut_box(
        [100.0, 40.0, 24.0],
        &[
            ([0.0, 0.0, 4.0], [bx, 40.0, 24.0]),
            ([bx + 20.0, 0.0, 4.0], [100.0, 40.0, 24.0]),
            ([bx, 0.0, 4.0], [bx + 20.0, 10.0, 24.0]),
            ([bx, 30.0, 4.0], [bx + 20.0, 40.0, 24.0]),
        ],
    )
}

/// The plate 40 x 40 x 4 with a block 20 x 20 x 20 at its centre: the feeder on the block
/// reaches every thin place of the plate.
fn plate_with_centre_block() -> Brep {
    cut_box(
        [40.0, 40.0, 24.0],
        &[
            ([0.0, 0.0, 4.0], [10.0, 40.0, 24.0]),
            ([30.0, 0.0, 4.0], [40.0, 40.0, 24.0]),
            ([10.0, 0.0, 4.0], [30.0, 10.0, 24.0]),
            ([10.0, 30.0, 4.0], [30.0, 40.0, 24.0]),
        ],
    )
}

#[test]
fn a_thin_plate_far_from_the_feeder_is_padded_thicker() {
    let f = sand(&plate_with_block(70.0), THIN_FEED);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(
        f[0].severity,
        Severity::Note,
        "one founder's practice is advice"
    );
    let what = &f[0].what;
    assert!(what.contains("about 4.0 mm"), "{what}");
    assert!(what.contains("no feeder near it"), "{what}");
    // Half of the block's 20 mm: the thickness from which the section is not thin any more.
    assert!(what.contains("under 10.0 mm"), "{what}");
}

/// The record shows one thing, a thin edge padded thicker, at one place of one video. The note says
/// that and no more: a pocket of metal has no source, and it can be a hot spot of its own.
#[test]
fn the_note_gives_only_what_its_source_shows() {
    let f = sand(&plate_with_block(70.0), THIN_FEED);
    let text = serde_json::to_string(&f).expect("json").to_lowercase();
    assert!(text.contains("padded a thin edge thicker"), "{text}");
    assert!(text.contains("pad the thin section thicker"), "{text}");
    for word in ["pocket", "far side", "relief"] {
        assert!(!text.contains(word), "{word}: {text}");
    }
    let path = common::data("rules/CAST-THIN-FEED.json");
    let rule = std::fs::read_to_string(path).expect("the rule");
    let rule: serde_json::Value = serde_json::from_str(&rule).expect("json");
    let source = rule["source"].as_str().expect("source");
    assert!(source.ends_with("https://youtu.be/KUJDB1jnomg?t=371"));
    assert_eq!(source.matches("https://").count(), 1, "{source}");
}

/// A pad on the far end alone leaves the thin strip between it and the feeder, so the fix names the
/// way up to the feeder. The reach has a source in our own rules, and the texts name it (#1539).
#[test]
fn the_padding_runs_up_to_the_feeder_and_the_reach_has_its_source() {
    let f = sand(&plate_with_block(70.0), THIN_FEED);
    let fix = serde_json::to_string(&f[0].suggestions).expect("json");
    assert!(fix.contains("all the way up to the feeder"), "{fix}");
    let text = serde_json::to_string(&f).expect("json");
    let reach = "the feeding distance in aluminium of CAST-RISER";
    assert!(text.contains(reach), "{text}");
    let rule = |id: &str| -> serde_json::Value {
        let path = common::data(&format!("rules/{id}.json"));
        let text = std::fs::read_to_string(path).expect("the rule");
        serde_json::from_str(&text).expect("json")
    };
    let numbers = rule(THIN_FEED)["numbers"].to_string();
    assert!(numbers.contains(reach), "{numbers}");
    assert!(numbers.contains("Chastain p. 105"), "{numbers}");
    assert_eq!(
        rule(THIN_FEED)["limits"]["fed_within_sections"],
        rule("CAST-JUNCTION")["limits"]["feed_distance_ratio"],
        "both are the one feeding distance"
    );
}

/// A thin end that freezes first is the wanted order, so the reason must not call it a fault.
#[test]
fn the_reason_says_that_a_thin_end_may_freeze_first() {
    let f = sand(&plate_with_block(70.0), THIN_FEED);
    let why = serde_json::to_string(&f[0].why).expect("json");
    assert!(
        why.contains("it is right that a thin end freezes first"),
        "{why}"
    );
}

/// A part with no thick section has no `CAST-RISER` note. The rule then measures from the heaviest
/// place that a feeder can stand on, so it speaks there too (docs/mold.md).
#[test]
fn without_a_thick_section_the_heaviest_place_counts_as_the_feeder() {
    let part = cut_box(
        [120.0, 40.0, 20.0],
        &[
            ([0.0, 0.0, 9.5], [90.0, 40.0, 20.0]),
            ([110.0, 0.0, 9.5], [120.0, 40.0, 20.0]),
            ([90.0, 0.0, 9.5], [110.0, 10.0, 20.0]),
            ([90.0, 30.0, 9.5], [110.0, 40.0, 20.0]),
        ],
    );
    assert!(sand(&part, "CAST-RISER").is_empty());
    assert_eq!(sand(&part, THIN_FEED).len(), 1);
}

#[test]
fn a_feeder_that_reaches_the_thin_place_needs_no_padding() {
    let f = sand(&plate_with_centre_block(), THIN_FEED);
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn common_parts_get_no_note() {
    let parts = [
        ("a plain plate", stored("parts/clean.brep.json")),
        ("a solid block", cut_box([60.0, 60.0, 40.0], &[])),
        ("a cup", stored("parts/cup.brep.json")),
    ];
    for (name, part) in parts {
        let f = sand(&part, THIN_FEED);
        assert!(f.is_empty(), "{name}: {f:?}");
    }
}

#[test]
fn the_note_is_of_sand_and_metal_molds() {
    let part = plate_with_block(70.0);
    for (process, material) in [
        ("gravity-permanent", "aluminium-a356"),
        ("zamak-gravity", "zamak-3"),
    ] {
        let f = found(&part, process, material, THIN_FEED);
        assert!(!f.is_empty(), "{process}: {f:?}");
    }
    // Plaster is neither a sand nor a metal mold, and injection changes nothing (the issue).
    for (process, material) in [("gravity-plaster", "aluminium-a356"), ("injection", "pp")] {
        let f = found(&part, process, material, THIN_FEED);
        assert!(f.is_empty(), "{process}: {f:?}");
    }
}

#[test]
fn the_note_takes_no_points() {
    let f = sand(&plate_with_block(70.0), THIN_FEED);
    assert_eq!(f.len(), 1);
    let w = mold::score::weights().expect("weights");
    let rating = mold::score::rate(&f, &w);
    assert_eq!(rating.verdict, Verdict::Ready);
    assert_eq!(rating.score, Some(100));
}
