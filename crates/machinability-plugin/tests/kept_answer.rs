//! The kept answer of the other sides after something changed (CamCraftLabs#1644, review of PR #1688): Export
//! report and Try the other sides take it only for the part and the settings that it was made from. Each field
//! of the settings is changed on its own between the two ratings. Provenance: our own geometry.

#[path = "../../machinability/tests/common/cells.rs"]
mod cells;
#[path = "../../machinability/tests/common/shapes.rs"]
mod shapes;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::coolant::Coolant;
use machinability::outlook::Kind;
use machinability::rotate::hint;
use machinability::settings::{ThreadSpec, six_axes};
use machinability::tapped::NamedThread;
use machinability_plugin::made_from::made_from;
use machinability_plugin::other_sides::{self, Sides};
use machinability_plugin::placed::Part;
use machinability_plugin::{Rated, rate_part, requirement};
use serde_json::json;
use std::collections::BTreeSet;

/// A block of 90 x 70 x 40 mm with a pocket 10 mm deep in its right side, `high` mm high.
fn part(high: f64) -> Brep {
    let pocket = [[80.0, 20.0, 10.0], [90.0, 50.0, 10.0 + high]];
    cells::without([90.0, 70.0, 40.0], &[pocket])
}

fn rate(b: &Brep, s: &Settings) -> Result<Rated, String> {
    rate_part(Part::still(b.clone()), s, &["Body1".into()], &[], None)
}

/// The rating of `part(20)` with the default settings, and the answer that the panel keeps of it.
fn kept() -> (Rated, Sides) {
    let r = rate(&part(20.0), &Settings::default()).expect("rate");
    let hint = hint("Body1", &r.brep, &r.analysis, &r.settings, &|_| true);
    let sides = other_sides::answer(hint.as_ref(), r.model.sides.from.clone());
    let there = sides.outlook.as_ref().expect("an outlook");
    assert_eq!(there.kind, Kind::Possible);
    (r, sides)
}

/// What Export report does with the kept `sides` and a new rating.
fn exported(sides: &Sides, mut r: Rated) -> Rated {
    sides.settle(&mut r).expect("settle");
    requirement::add(&mut r, Some("score>=40"));
    sides.stay(&mut r);
    r
}

type Change = (&'static str, fn(&mut Settings));

/// A change of each field of the settings.
const CHANGES: [Change; 28] = [
    ("directions", |s| s.directions = six_axes()),
    ("tool_min_radius", |s| s.tool_min_radius = 1.0),
    ("max_depth_ratio", |s| s.max_depth_ratio += 1.0),
    ("min_wall", |s| s.min_wall += 0.5),
    ("max_wall_ratio", |s| s.max_wall_ratio += 1.0),
    ("max_hole_ratio", |s| s.max_hole_ratio += 1.0),
    ("min_drill", |s| s.min_drill += 0.5),
    ("max_through_floor_ratio", |s| {
        s.max_through_floor_ratio += 1.0
    }),
    ("spacing", |s| s.spacing += 0.5),
    ("machine_stock_faces", |s| s.machine_stock_faces = true),
    ("stock", |s| s.stock = Some([80.0, 60.0, 30.0])),
    ("travel", |s| s.travel = Some([80.0, 60.0, 30.0])),
    ("machine", |s| s.machine = Some("tormach-770mx".into())),
    ("material", |s| s.material = "abs".into()),
    ("coolant", |s| s.coolant = Coolant::Mist),
    ("min_grip", |s| s.min_grip += 1.0),
    ("vise_width", |s| s.vise_width += 50.0),
    ("threads", |s| {
        s.threads.push(ThreadSpec {
            spec: "M6".into(),
            depth: 10.0,
            hole_depth: None,
        })
    }),
    ("tapped", |s| s.tapped.push("M5 x 0.8".into())),
    ("hole_threads", |s| {
        s.hole_threads.push(NamedThread {
            face: 0,
            thread: "M5 x 0.8".into(),
        })
    }),
    ("bored_holes", |s| s.bored_holes.push(0)),
    ("workholding_height", |s| s.workholding_height = Some(50.0)),
    ("tool_length", |s| s.tool_length = Some(50.0)),
    ("finish_ra", |s| s.finish_ra = 0.8),
    ("draft_angles", |s| s.draft_angles.push(7.5)),
    ("draft_tolerance", |s| s.draft_tolerance += 0.1),
    ("hardened", |s| s.hardened = true),
    ("square_fit", |s| s.square_fit = Some(true)),
];
const MORE: [Change; 3] = [
    ("seal_faces", |s| s.seal_faces.push(0)),
    ("own", |s| s.own.push("mill".into())),
    ("prototype", |s| s.prototype = true),
];

fn changes() -> impl Iterator<Item = Change> {
    CHANGES.into_iter().chain(MORE)
}

/// A new field of the settings has to come into the list above.
#[test]
fn each_setting_is_changed_here() {
    let mut all = Settings::default();
    changes().for_each(|(_, change)| change(&mut all));
    let all = json!(all);
    let fields: BTreeSet<&str> = all
        .as_object()
        .expect("fields")
        .keys()
        .map(|k| &k[..])
        .collect();
    let named: BTreeSet<&str> = changes().map(|(name, _)| name).collect();
    assert_eq!(named, fields);
}

/// The case of the review: a block that is too small, saved after the answer. The export said 45 and "costly, but
/// possible", and met `score>=40`.
#[test]
fn a_stock_that_is_saved_after_the_answer_counts_in_the_report() {
    let (r, sides) = kept();
    let same = exported(&sides, r);
    assert!(same.analysis.score >= 40.0);
    assert_eq!(same.reply["requirement"]["verdict"], "passed");
    assert!(same.report.verdict.contains("costly, but possible"));

    let s = Settings {
        stock: Some([80.0, 60.0, 30.0]),
        ..Settings::default()
    };
    let out = exported(&sides, rate(&part(20.0), &s).expect("rate"));
    assert_eq!(out.analysis.score, 39.0);
    assert_eq!(out.reply["score"], 39.0);
    assert_eq!(out.reply["verdict"], "impossible on 3-axis as designed");
    assert_eq!(out.reply["requirement"]["verdict"], "failed");
    assert!(!out.report.verdict.contains("possible;"));
    // The button asks again.
    assert!(out.model.sides.ask && out.model.sides.outlook.is_none());
}

/// Whatever else changed, the report has the new rating as it is, with its own words on the other sides.
#[test]
fn each_changed_setting_drops_the_kept_answer() {
    let (r, sides) = kept();
    for (name, change) in changes() {
        let mut s = Settings::default();
        change(&mut s);
        assert_ne!(made_from(&r.brep, &s), sides.from, "{name}");
        let (Ok(fresh), Ok(again)) = (rate(&r.brep, &s), rate(&r.brep, &s)) else {
            assert_eq!(name, "bored_holes"); // the block has no hole to bore
            continue;
        };
        let out = exported(&sides, again);
        assert_eq!(out.analysis.score, fresh.analysis.score, "{name}");
        assert_eq!(out.analysis.verdict, fresh.analysis.verdict, "{name}");
        assert_eq!(out.reply["verdict"], fresh.reply["verdict"], "{name}");
        assert_eq!(out.report.items.len(), fresh.report.items.len(), "{name}");
        assert_eq!(out.model.sides, fresh.model.sides, "{name}");
    }
}

/// Another part with the same settings, and a panel of an older version, which does not say what it was made from.
#[test]
fn another_part_or_an_older_panel_drops_it_too() {
    let (r, sides) = kept();
    let other = rate(&part(20.01), &Settings::default()).expect("rate");
    let score = other.analysis.score;
    assert_eq!(exported(&sides, other).analysis.score, score);
    let old = Sides {
        from: None,
        ..sides.clone()
    };
    assert_eq!(exported(&old, r).analysis.score, score);
}

/// Try the other sides after the settings changed: the findings of the panel are those of the old settings, so it
/// gets the whole new rating; with the same settings it keeps its step.
#[test]
fn a_new_answer_never_stands_beside_the_findings_of_other_settings() {
    let (r, _) = kept();
    let mut panel = r.model.clone();
    assert!(!other_sides::take(&mut panel, &r.model));
    let s = Settings {
        tool_min_radius: 1.0,
        ..Settings::default()
    };
    let new = rate(&r.brep, &s).expect("rate").model;
    assert!(other_sides::take(&mut panel, &new));
    assert_eq!(panel, new);
}
