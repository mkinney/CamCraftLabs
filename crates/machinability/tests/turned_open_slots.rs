//! A narrow slot keeps its width and its findings at every turn, also when only one of its walls
//! can give the direction across it (CamCraftLabs#1253) or none (CamCraftLabs#1311): a slot that
//! opens into a pocket, a slot with one curved wall, slots with teeth and one with no plane wall.
//! The parts are those of the reviews of CamCraftLabs#1278 and #1371, and those of
//! CamCraftLabs#1311. Provenance: our own geometry over the crate's own analysis.

#[path = "common/open_slots.rs"]
mod open_slots;
#[path = "common/shapes.rs"]
mod shapes;

use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::{Settings, access, analyze, walls};
use open_slots::{
    Outline, l_slot, plain_slot, plate_with, slot_into_pocket, slot_with_curved_wall, toothed_slot,
    without_plane_walls, z_slot,
};

const NARROW: [&str; 3] = ["MACH-DEEP-NARROW", "MACH-SMALL-FEATURE", "MACH-SLOT-DEPTH"];

/// The width of the only pocket floor of a part.
fn width(b: &Brep) -> f64 {
    let s = Settings::default();
    let mesh = Mesh::from_brep(b);
    let acc = access::compute(b, &mesh, &s);
    let floors = walls::pocket_floors(b, &mesh, &acc, &s);
    assert_eq!(floors.len(), 1, "one pocket floor");
    floors[0].width
}

/// How many findings of `rule` a part has.
fn count(b: &Brep, rule: &str) -> usize {
    let a = analyze("slot", b, &Settings::default()).expect("analysis");
    let of_rule = a.report.findings.iter().filter(|f| f.rule_id == rule);
    of_rule.count()
}

/// The slot `o`, 14 deep, is `low` to `high` wide and has each of `rules` once at every turn.
fn keeps(o: &Outline, turns: &[f64], range: (f64, f64), rules: &[&str]) {
    keeps_as(|turn| plate_with(o, turn, 14.0), turns, range, rules);
}

/// The same for a part that `part` makes for a turn.
fn keeps_as(part: impl Fn(f64) -> Brep, turns: &[f64], (low, high): (f64, f64), rules: &[&str]) {
    for &turn in turns {
        let b = part(turn);
        let w = width(&b);
        assert!(
            (low..=high).contains(&w),
            "turn {turn}: {w} mm wide, expected {low} to {high}"
        );
        for rule in rules {
            assert_eq!(count(&b, rule), 1, "turn {turn}: {rule}");
        }
    }
}

/// From many points of the slot a ray leaves through its open end and hits a wall of the pocket.
/// The width was then taken along the slot, 10 mm, and the three findings were lost.
#[test]
fn a_slot_that_opens_into_a_pocket_keeps_its_width_and_findings() {
    let turns = [0.0, 45.0, 285.0, 300.0, 315.0, 330.0, 345.0];
    let o = slot_into_pocket();
    keeps(&o, &turns, (2.99, 3.01), &NARROW);
    for turn in turns {
        assert_eq!(count(&plate_with(&o, turn, 14.0), "MACH-UNDERCUT"), 0);
    }
}

/// Only the flat wall gives a direction, on whichever side of the probe it lies. At 45 degrees the
/// first ray hits the curved wall, and the slot was measured along a slanted line, 4.5 mm.
#[test]
fn a_slot_with_one_curved_wall_keeps_its_width_and_findings() {
    let turns = [0.0, 30.0, 45.0, 60.0, 135.0, 225.0, 315.0];
    keeps(&slot_with_curved_wall(), &turns, (3.1, 3.31), &NARROW[..1]);
}

/// The normal of a tooth points along the slot as much as across it; the flat wall opposite gives
/// the narrower span, and that one counts.
#[test]
fn a_slot_with_teeth_on_one_wall_keeps_its_width_and_findings() {
    let turns = [0.0, 15.0, 45.0, 75.0, 90.0, 180.0, 270.0];
    keeps(&toothed_slot(false), &turns, (3.0, 3.49), &NARROW[..1]);
}

/// With teeth on both walls no wall gives the direction across the slot: its long floor does. The
/// slanted normal of a tooth must not replace it (4.9 mm along the plate, 4.95 at 45 degrees).
#[test]
fn a_slot_with_teeth_on_both_walls_keeps_its_width_and_finding() {
    let turns = [0.0, 15.0, 30.0, 45.0, 75.0, 90.0, 180.0, 270.0];
    keeps(&toothed_slot(true), &turns, (3.0, 3.49), &NARROW[..1]);
}

/// No wall is a plane face, so again only the floor gives the direction. At 45 degrees the slot
/// was measured 4.24 mm wide and lost its finding (CamCraftLabs#1311).
#[test]
fn a_slot_with_no_plane_wall_keeps_its_width_and_findings() {
    let turns = [0.0, 15.0, 30.0, 45.0, 60.0, 90.0, 135.0];
    let part = |turn| without_plane_walls(plate_with(&plain_slot(), turn, 14.0));
    // MACH-SLOT-DEPTH asks for two flat walls, so it does not look at this slot at any turn.
    keeps_as(part, &turns, (2.99, 3.01), &NARROW[..2]);
}

/// The outline of a slot with a bend can also be long, but its narrowest direction is not the one
/// across the slot: the Z was then 3.84 mm wide and the L 3.73, without the finding (review of
/// CamCraftLabs#1371). Such a floor starts along the sides of the plate, which is right here.
#[test]
fn a_bent_slot_with_no_plane_wall_along_the_plate_keeps_its_width_and_finding() {
    for (o, w) in [(z_slot(), 3.0), (l_slot(3.0), 3.0), (l_slot(3.4), 3.4)] {
        let part = |turn| without_plane_walls(plate_with(&o, turn, 14.0));
        keeps_as(part, &[0.0, 90.0], (w - 0.01, w + 0.01), &NARROW[..1]);
    }
}
