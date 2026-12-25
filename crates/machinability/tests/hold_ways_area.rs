//! The contact of the vise jaws is the area where the two faces lie opposite each other, not the box
//! round it (CamCraftLabs#1084): the tips of thin crossed ribs are no place for the jaws, the reason
//! gives the area, and it says when the jaws touch little of a tall part.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{Box3, at, joined};
use common::data;
use machinability::brep::Brep;
use machinability::geom::{V, dot};
use machinability::plan::{Hold, hold};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze, reader};

const Y: V = [0.0, 1.0, 0.0];
const ENDS: [V; 2] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
const MIDDLE: (f64, f64, f64) = (0.0, 0.0, 0.0);

fn part(path: &str) -> Brep {
    reader::load(&data(&format!("{path}.brep.json"))).expect("load")
}

fn from(b: &Brep, directions: &[V]) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
}

/// The faces of the setup `side`, and the reason for its first way.
fn setup<'a>(a: &'a Analysis, side: &str) -> (&'a Hold, &'a str) {
    let i = a.setup_plan.iter().position(|p| p.side == side);
    let i = i.expect(side);
    (&a.setup_plan[i].hold, &a.hold_ways[i][0].reason)
}

/// The same part with its faces written the other way round.
fn reversed(b: &Brep) -> Brep {
    let (mut b, last) = (b.clone(), b.faces.len() - 1);
    b.faces.iter_mut().for_each(|f| f.id = last - f.id);
    b.faces.reverse();
    for e in &mut b.edges {
        e.faces.iter_mut().for_each(|f| *f = last - *f);
    }
    b
}

/// The vise closes along Y.
fn by_the_sides(b: &Brep, h: &Hold) -> bool {
    let Hold::Vise { faces } = h else {
        return false;
    };
    let mut normals = faces.iter().map(|f| b.faces[*f].normal);
    normals.all(|n| dot(n, Y).abs() > 0.999)
}

/// The stored part of the review: a plate with two crossed ribs, 2 mm wide at the tip. On its end it
/// is held by the edges of the plate.
#[test]
fn crossed_ribs_of_a_stored_part_are_not_gripped() {
    for (dir, faces) in [("parts", [0, 2]), ("solidcraft", [0, 2])] {
        let a = from(&part(&format!("{dir}/drafted_rib")), &ENDS);
        for side in ["right", "left"] {
            let (held, why) = setup(&a, side);
            assert_eq!(*held, Hold::Vise { faces }, "{dir} {side}");
            assert!(why.contains("100.0 mm apart"), "{why}");
            assert!(why.contains("share 10.0 x 100.0 mm"), "{why}");
        }
    }
}

/// The plates of the review, with thin ribs in a cross or a T on them.
#[test]
fn thin_ribs_in_a_cross_or_a_t_are_not_gripped() {
    let plates = [
        (80.0, 80.0, 10.0),
        (100.0, 60.0, 10.0),
        (100.0, 60.0, 15.0),
        (80.0, 40.0, 15.0),
        (120.0, 90.0, 12.0),
    ];
    for (x, y, h) in plates {
        for wide in [2.0, 3.0, 5.0] {
            for tall in [10.0, 20.0] {
                for off in [0.0, (x - wide) / 2.0] {
                    let along = at((x, wide, h + tall), MIDDLE);
                    let across = at((wide, y, h + tall), (off, 0.0, 0.0));
                    let b = joined(&[at((x, y, h), MIDDLE), along, across]);
                    for b in [reversed(&b), b] {
                        for d in ENDS {
                            let held = hold(&b, d, &[], 3.0, 101.6);
                            let what = format!("{x} x {y} x {h}, {wide} x {tall}, {off}, {d:?}");
                            assert!(by_the_sides(&b, &held), "{what}: {held:?}");
                        }
                    }
                }
            }
        }
    }
}

/// A flange along the end that a bracket stands on, or a rib up the back of a plate, is 14 or 4 mm of
/// a part that stands 100 or 40 mm tall: the sides are over the whole height.
#[test]
fn a_low_flange_gives_way_to_sides_of_the_full_height() {
    let bracket = |(x, y, h): (f64, f64, f64), foot: f64| -> [Box3; 2] {
        let off = (x - foot) / 2.0;
        [
            at((x, y, h), MIDDLE),
            at((foot, y, h + 10.0), (off, 0.0, 0.0)),
        ]
    };
    for (plate, foot) in [((100.0, 60.0, 15.0), 14.0), ((80.0, 40.0, 15.0), 10.0)] {
        let b = joined(&bracket(plate, foot));
        for d in ENDS {
            let held = hold(&b, d, &[], 3.0, 101.6);
            assert!(by_the_sides(&b, &held), "{plate:?} {d:?}: {held:?}");
        }
    }
}

/// The number after "share", in mm².
fn area(why: &str) -> f64 {
    let (_, rest) = why.split_once("share ").expect("share");
    let (number, _) = rest.split_once(" mm² of ").expect("an area");
    number.parse().expect("a number")
}

/// The reason gives the area when the faces do not fill the box round it.
#[test]
fn the_reason_gives_the_area_where_the_faces_meet() {
    // The sides of a plate 15 thick with a rib 6 wide and 10 high across it.
    let plate = at((100.0, 60.0, 15.0), MIDDLE);
    let b = joined(&[plate, at((6.0, 60.0, 25.0), MIDDLE)]);
    let a = from(&b, &ENDS);
    let (held, why) = setup(&a, "right");
    assert!(by_the_sides(&b, held), "{held:?}");
    assert!(why.contains("1560.0 mm² of 25.0 x 100.0 mm"), "{why}");
    // The two flat ends of a disc: a circle, whose mesh is a little smaller.
    let a = from(&shapes::disc(60.0, 20.0), &[ENDS[0]]);
    let (_, why) = setup(&a, "right");
    let circle = 900.0 * std::f64::consts::PI;
    assert!((area(why) / circle - 1.0).abs() < 0.005, "{why}");
    // A plain plate, held across its 15 mm, fills it.
    let a = from(&joined(&[plate]), &ENDS);
    let (_, why) = setup(&a, "right");
    assert!(why.contains("share 60.0 x 100.0 mm"), "{why}");
}

/// The only pair of a stored part is two faces side by side: the reason does not say "0.0 x 0.0 mm".
#[test]
fn faces_that_are_not_opposite_are_named_as_such() {
    let s = Settings {
        directions: vec![ENDS[0], ENDS[1], Y, [0.0, -1.0, 0.0]],
        machine_stock_faces: true,
        ..Settings::default()
    };
    let b = part("../mold/test-parts/tray971_low");
    let a = analyze("part", &b, &s).expect("analyze");
    let (held, why) = setup(&a, "back");
    assert_eq!(*held, Hold::Vise { faces: [4, 8] });
    assert!(why.contains("they do not lie opposite each other"), "{why}");
    assert!(!why.contains("0.0 x 0.0"), "{why}");
    assert!(!why.contains("touch only"), "{why}");
}

/// The plate of the review on its end, held by a boss of 24 mm: the reason says that this is little
/// for a part that stands 150 mm tall. A grip over the whole height gets no such words.
#[test]
fn a_small_grip_on_a_tall_part_is_named() {
    let plate = at((150.0, 120.0, 15.0), MIDDLE);
    let boss = at((24.0, 24.0, 25.0), (60.0, 0.0, 0.0));
    let b = joined(&[plate, boss]);
    let a = from(&b, &ENDS);
    let small = "the jaws touch only 24.0 mm of a part that stands 150.0 mm tall";
    let (_, why) = setup(&a, "left");
    assert!(why.contains(small), "{why}");
    let a = from(&part("parts/machinability_demo"), &ENDS);
    for side in ["right", "left"] {
        let (_, why) = setup(&a, side);
        assert!(!why.contains("touch only"), "{why}");
    }
}

/// Of two pairs with the same opening and the same contact, the lower one is gripped.
#[test]
fn of_equal_pairs_the_lower_one_is_gripped() {
    let a = from(&part("parts/sheet_holes_channel"), &six_axes());
    let (held, _) = setup(&a, "right");
    assert_eq!(*held, Hold::Vise { faces: [33, 34] });
}

/// The part of the review of CamCraftLabs#1202: a firm pair 60 mm apart shares a strip 3 mm wide, and
/// the pair 15 mm apart has ten times its contact. Firmness counts for a factor, not for any amount:
/// the jaws stay on the large contact.
#[test]
fn a_firm_grip_on_a_narrow_strip_gives_way_to_much_more_contact() {
    let b = joined(&[
        at((95.0, 50.0, 8.0), MIDDLE),
        at((40.0, 40.0, 10.0), (0.0, -15.0, 5.0)),
    ]);
    for written in [reversed(&b), b] {
        let a = from(&written, &ENDS);
        for side in ["right", "left"] {
            let (_, why) = setup(&a, side);
            assert!(why.contains("15.0 mm apart"), "{why}");
            assert!(why.contains("share 30.0 x 40.0 mm"), "{why}");
        }
    }
}

/// Thin plates with crossed ribs in a sweep like the audit's (CamCraftLabs#1202): ribs 2 to 5 mm wide
/// and 8 mm high on plates 5 to 12 mm thick. None is held by the rib tips.
#[test]
fn no_thin_plate_is_held_by_the_tips_of_crossed_ribs() {
    let plates = [
        (80.0, 80.0, 5.0),
        (80.0, 80.0, 8.0),
        (95.0, 95.0, 6.0),
        (100.0, 60.0, 6.0),
        (100.0, 80.0, 10.0),
        (100.0, 80.0, 12.0),
    ];
    for (x, y, h) in plates {
        for wide in [2.0, 3.0, 4.0, 5.0] {
            let along = at((x, wide, h + 8.0), MIDDLE);
            let across = at((wide, y, h + 8.0), MIDDLE);
            let b = joined(&[at((x, y, h), MIDDLE), along, across]);
            for b in [reversed(&b), b] {
                for d in ENDS {
                    let held = hold(&b, d, &[], 3.0, 101.6);
                    let what = format!("{x} x {y} x {h}, {wide}, {d:?}");
                    assert!(by_the_sides(&b, &held), "{what}: {held:?}");
                }
            }
        }
    }
}

/// The plate of the audit (CamCraftLabs#1202): a thin plate with two crossed ribs in the middle. The
/// rib tips share more area than the sides, but they are no firm grip: the jaws close on the sides of
/// the plate, however the faces are written and from which end.
#[test]
fn a_thin_plate_with_crossed_ribs_is_held_by_its_sides() {
    let b = joined(&[
        at((95.0, 95.0, 6.0), MIDDLE),
        at((95.0, 4.0, 14.0), MIDDLE),
        at((4.0, 95.0, 14.0), MIDDLE),
    ]);
    for written in [reversed(&b), b.clone()] {
        for d in ENDS {
            let held = hold(&written, d, &[], 3.0, 101.6);
            let what = format!("{d:?}: {held:?}");
            assert!(by_the_sides(&written, &held), "{what}");
        }
    }
    let a = from(&b, &ENDS);
    for side in ["right", "left"] {
        let (_, why) = setup(&a, side);
        assert!(why.contains("95.0 mm apart"), "{why}");
        assert!(!why.contains("14.0 mm apart"), "{why}");
        assert!(!why.contains("touch only"), "{why}");
    }
}
