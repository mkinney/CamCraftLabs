//! What the Make it page (CamCraftLabs#1295) must never tell a beginner: to drill where the drawing
//! has no hole, and to clamp a part by too little metal.
//! Provenance: our own tests and our own parts (tools/solidcraft-parts/make-it/holes and the parts
//! of the other checks); the depths are worked out by hand.

mod common;

use common::data;
use machinability::worksheet::{Answers, Sheet, make, words};
use machinability::{Settings, reader};

fn sheet(path: &str) -> Sheet {
    let b = reader::load(&data(&format!("{path}.brep.json"))).expect("load");
    make("part", &b, &Settings::default(), &Answers::default()).expect("sheet")
}

/// The steps that drill, in order.
fn drills(s: &Sheet) -> Vec<&str> {
    let lines = s.sections.iter().flat_map(|x| &x.lines);
    let steps = lines.filter(|l| l.step.is_some()).map(|l| l.text.as_str());
    steps
        .filter(|t| t.starts_with("Holes") && t.contains("drill"))
        .collect()
}

#[test]
fn a_hole_through_one_wall_stops_behind_that_wall() {
    // The wall is 6 mm: 6 + 0.3 x 5 + 1. The far wall starts 44 mm below this side.
    let s = sheet("make-it/holes/wall_hole");
    assert!(s.ready);
    let steps = drills(&s);
    assert_eq!(steps.len(), 1, "{steps:?}");
    assert!(steps[0].contains("tip is 8.5 mm below"), "{steps:?}");
    assert!(steps[0].contains("no deeper"), "{steps:?}");
}

#[test]
fn a_blind_hole_under_a_counterbore_stays_blind() {
    // The bore ends 15 mm below the top, and it is drilled before the counterbore is milled.
    let s = sheet("make-it/holes/blind_counterbore");
    assert!(s.ready);
    let steps = drills(&s);
    assert_eq!(steps.len(), 1, "{steps:?}");
    assert!(steps[0].contains("15 mm deep, counted from the top"));
    // One that goes through is still drilled through: 20 + 0.3 x 9 + 1.
    let through = sheet("make-it/soft_jaw");
    assert!(drills(&through)[0].contains("tip is 23.7 mm below"));
}

#[test]
fn two_blind_holes_on_one_line_keep_the_metal_between_them() {
    let s = sheet("make-it/holes/two_blind_holes");
    assert!(s.ready);
    let steps = drills(&s);
    assert_eq!(steps.len(), 2, "{steps:?}");
    assert!(steps[0].contains("drill 8 mm deep"), "{steps:?}");
    assert!(steps[1].contains("drill 5 mm deep"), "{steps:?}");
}

#[test]
fn a_drill_with_no_room_behind_the_hole_is_not_given() {
    // The point of an 8 mm drill needs 2.4 mm and some air, and the slot is 4 mm wide.
    let s = sheet("make-it/holes/narrow_slot_hole");
    assert!(drills(&s).is_empty());
    assert!(words::text(&s, false).contains("Not on this page: face"));
}

#[test]
fn a_thin_plate_is_not_held_by_tape() {
    let s = sheet("parts/thin_plate");
    let text = words::text(&s, true);
    assert!(!s.ready && text.contains("no safe way to hold it"));
    assert!(!text.contains("tape") && !text.contains("Cut off the rest"));
}

#[test]
fn jaws_on_a_thin_leg_or_on_free_walls_are_no_hold() {
    // A 2 mm leg with the other leg far out over nothing, two free walls of 1.5 mm, and a strip of
    // 2.5 mm with the ends of two ribs.
    for part in ["l_bracket", "u_channel", "ribbed_flange"] {
        let s = sheet(&format!("other-ways/{part}"));
        let text = words::text(&s, true);
        assert!(!s.ready, "{part}");
        assert!(text.contains("not enough metal for the jaws"), "{part}");
        assert!(!text.contains("The jaws touch"), "{part}");
    }
}

#[test]
fn the_height_of_the_grip_is_what_the_jaws_touch() {
    // The base of the angle is 8 mm, and the jaws stay 2.5 mm under the cut: its leg does not count.
    let angle = words::text(&sheet("other-ways/machined_angle"), false);
    assert!(angle.contains("The jaws touch 5.5 mm"), "{angle}");
    // The five examples are held as before.
    for (part, grip) in [("bracket", "5.5"), ("cover", "7.5"), ("soft_jaw", "17.5")] {
        let s = sheet(&format!("make-it/{part}"));
        let want = format!("The jaws touch {grip} mm");
        assert!(s.ready && words::text(&s, false).contains(&want), "{part}");
    }
}
