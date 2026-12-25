//! The jaws do not reach every land in one plane at once (CamCraftLabs#1084): fins or pads across a
//! plate that stands on its end count together only when they are close to each other. Far apart, their
//! tips do not win over the sides, and the reason still says how little the jaws touch.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{Box3, at, joined};
use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot};
use machinability::plan::{Hold, hold};
use machinability::{Analysis, Settings, analyze, reader};

const ENDS: [V; 2] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
type V3 = (f64, f64, f64);

fn from_the_ends(b: &Brep) -> Analysis {
    let s = Settings {
        directions: ENDS.to_vec(),
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
}

/// A plate with `n` ribs across it, `wide` and `tall`, evenly spaced from end to end.
fn ribbed((x, y, h): V3, n: i32, wide: f64, tall: f64) -> Brep {
    let step = (x - wide) / f64::from(n - 1);
    let rib = |i: i32| {
        let cx = (wide - x) / 2.0 + f64::from(i) * step;
        at((wide, y, h + tall), (cx, 0.0, 0.0))
    };
    let mut part: Vec<Box3> = vec![at((x, y, h), (0.0, 0.0, 0.0))];
    part.extend((0..n).map(rib));
    joined(&part)
}

/// The part as it is, and with its faces written the other way round.
fn both_orders(b: Brep) -> [Brep; 2] {
    let (mut r, last) = (b.clone(), b.faces.len() - 1);
    r.faces.iter_mut().for_each(|f| f.id = last - f.id);
    r.faces.reverse();
    for e in &mut r.edges {
        e.faces.iter_mut().for_each(|f| *f = last - *f);
    }
    [b, r]
}

/// The vise closes along Y, on the sides of the plate.
fn by_the_sides(b: &Brep, h: &Hold) -> bool {
    let Hold::Vise { faces } = h else {
        return false;
    };
    let mut normals = faces.iter().map(|f| b.faces[*f].normal);
    normals.all(|n| dot(n, [0.0, 1.0, 0.0]).abs() > 0.999)
}

/// The plate of the review: the plan and the reason name its sides, 70 mm apart, not one fin tip.
#[test]
fn a_finned_plate_on_its_end_is_held_by_its_sides() {
    for b in both_orders(ribbed((90.0, 70.0, 12.0), 5, 4.0, 8.0)) {
        let a = from_the_ends(&b);
        assert!(!a.setup_plan.is_empty());
        for (p, ways) in a.setup_plan.iter().zip(&a.hold_ways) {
            assert!(by_the_sides(&b, &p.hold), "{}: {:?}", p.side, p.hold);
            let why = &ways[0].reason;
            assert!(why.contains("70.0 mm apart"), "{why}");
            assert!(!why.contains("touch only"), "{why}");
        }
    }
}

/// The sweep of the review: plates that all fit the vise by their sides, with thin fins across them.
#[test]
fn thin_fins_across_a_plate_are_not_gripped() {
    let plates = [
        (80.0, 50.0, 5.0),
        (90.0, 70.0, 12.0),
        (100.0, 60.0, 10.0),
        (120.0, 80.0, 8.0),
        (150.0, 100.0, 10.0),
    ];
    let mut wrong = Vec::new();
    for plate in plates {
        for n in [4, 5, 7, 9] {
            for wide in [2.0, 3.0, 4.0] {
                for tall in [8.0, 10.0, 20.0, 30.0] {
                    for b in both_orders(ribbed(plate, n, wide, tall)) {
                        for d in ENDS {
                            let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
                            if !by_the_sides(&b, &held) {
                                wrong.push(format!("{plate:?}, {n} x {wide} x {tall}, {held:?}"));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} setups, first {}",
        wrong.len(),
        wrong[0]
    );
}

/// The plate of the review with pads across it, too wide for the vise by its sides: the jaws close on
/// one pad, and the next one is far away.
#[test]
fn pads_far_apart_do_not_hide_a_small_grip() {
    for n in [2, 3] {
        for wide in [6.0, 12.0] {
            for b in both_orders(ribbed((150.0, 120.0, 15.0), n, wide, 6.0)) {
                let a = from_the_ends(&b);
                let small =
                    format!("the jaws touch only {wide:.1} mm of a part that stands 150.0 mm tall");
                for ways in &a.hold_ways {
                    let why = &ways[0].reason;
                    assert!(why.contains(&small), "{n} x {wide}: {why}");
                }
            }
        }
    }
}

/// A slot across a block, near its foot, does not make the grip small: the jaws reach over it.
#[test]
fn a_slot_near_the_foot_does_not_make_the_grip_small() {
    let foot = at((5.0, 60.0, 40.0), (-47.5, 0.0, 0.0));
    let top = at((85.0, 60.0, 40.0), (7.5, 0.0, 0.0));
    let core = at((100.0, 60.0, 34.0), (0.0, 0.0, 3.0));
    for b in both_orders(joined(&[foot, top, core])) {
        for ways in &from_the_ends(&b).hold_ways {
            let why = &ways[0].reason;
            assert!(why.contains("40.0 mm apart"), "{why}");
            assert!(!why.contains("touch only"), "{why}");
        }
    }
}

/// The two flanges of a beam that lies flat are lower than the jaws are apart: the jaws meet both, and
/// the beam is held across them, not by its ends, which are farther apart.
#[test]
fn the_two_flanges_of_a_beam_count_together() {
    for (x, y, h) in [(80.0, 50.0, 40.0), (150.0, 90.0, 40.0)] {
        let flange = |z: f64| at((x, y, 4.0), (0.0, 0.0, z));
        let web = at((x, 4.0, h), (0.0, 0.0, 0.0));
        for b in both_orders(joined(&[flange(0.0), flange(h - 4.0), web])) {
            for d in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
                let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
                assert!(by_the_sides(&b, &held), "{x} x {y}: {held:?}");
            }
        }
    }
}

/// The stored part of the review: two 3 x 3 mm tabs in one plane, far apart, on a part 46 mm tall.
#[test]
fn two_small_tabs_of_a_stored_part_are_named_as_a_small_grip() {
    let path = data("parts/sheet_holes_channel.brep.json");
    let a = from_the_ends(&reader::load(&path).expect("load"));
    assert_eq!(a.setup_plan.len(), 2);
    for ways in &a.hold_ways {
        let why = &ways[0].reason;
        assert!(
            why.contains("touch only 3.0 mm of a part that stands 46.0 mm tall"),
            "{why}"
        );
    }
}

/// A core 150 mm tall with a flange at its foot, and the same flange at its top: the jaws hold the
/// lower one, 10 mm high, with and without the other.
#[test]
fn a_second_flange_far_up_does_not_hide_a_small_grip() {
    let flange = |z: f64| at((60.0, 60.0, 10.0), (0.0, 0.0, z));
    let core = at((30.0, 30.0, 150.0), (0.0, 0.0, 0.0));
    for part in [
        vec![core, flange(0.0)],
        vec![core, flange(0.0), flange(140.0)],
    ] {
        for b in both_orders(joined(&part)) {
            let s = Settings {
                directions: vec![[0.0, 0.0, 1.0]],
                ..Settings::default()
            };
            let a = analyze("part", &b, &s).expect("analyze");
            let why = &a.hold_ways[0][0].reason;
            assert!(
                why.contains("touch only 10.0 mm of a part that stands 150.0 mm tall"),
                "{why}"
            );
        }
    }
}

/// `n` lands on both sides of a core, `wide` and `groove` apart, with a step of `edge` at the top and
/// the bottom edge: the grooved parts of the review of CamCraftLabs#1202.
fn grooved((n, wide, groove): (i32, f64, f64), edge: f64) -> Brep {
    let pitch = wide + groove;
    let tall = f64::from(n) * pitch - groove + 2.0 * edge;
    let land = |i: i32| at((60.0, 40.0, wide), (0.0, 0.0, edge + f64::from(i) * pitch));
    let mut part = vec![at((60.0, 30.0, tall), (0.0, 0.0, 0.0))];
    part.extend((0..n).map(land));
    joined(&part)
}

/// An edge break at the top and the bottom of a grooved side leaves the lands their grip over nearly
/// the whole height: no words about tipping, as with no edge break (CamCraftLabs#1202).
#[test]
fn a_grooved_side_with_an_edge_break_is_no_small_grip() {
    let s = Settings {
        directions: vec![[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]],
        ..Settings::default()
    };
    for lands in [(6, 4.0, 3.0), (7, 4.0, 3.0), (8, 5.0, 3.0), (10, 3.0, 2.0)] {
        for edge in [0.0, 0.5, 1.0] {
            for b in both_orders(grooved(lands, edge)) {
                let a = analyze("part", &b, &s).expect("analyze");
                assert!(!a.hold_ways.is_empty());
                for ways in &a.hold_ways {
                    let why = &ways[0].reason;
                    assert!(why.contains("40.0 mm apart"), "{lands:?}, {edge}: {why}");
                    assert!(!why.contains("touch only"), "{lands:?}, {edge}: {why}");
                }
            }
        }
    }
}

/// A stored part whose jaws touch seven letters in one plane, which reach over 88 of the 105 mm that it
/// stands tall: no words that they touch only the 12.9 mm of one letter (CamCraftLabs#1202).
#[test]
fn the_letters_of_a_stored_part_are_no_small_grip() {
    let path = data("../mold/test-parts/keychain.brep.json");
    let a = from_the_ends(&reader::load(&path).expect("load"));
    assert_eq!(a.setup_plan.len(), 2);
    for ways in &a.hold_ways {
        let why = &ways[0].reason;
        assert!(why.contains("3.0 mm apart"), "{why}");
        assert!(!why.contains("touch only"), "{why}");
    }
}

/// Two pads that reach over 28 of 40 mm leave more than a fifth of the height free: the jaws touch one
/// pad of 6 mm, and the words stay (CamCraftLabs#1202).
#[test]
fn two_pads_that_leave_the_ends_free_are_a_small_grip() {
    let pad = |z: f64| at((60.0, 40.0, 6.0), (0.0, 0.0, z));
    let core = at((150.0, 30.0, 40.0), (0.0, 0.0, 0.0));
    let s = Settings {
        directions: vec![[0.0, 0.0, 1.0]],
        ..Settings::default()
    };
    for b in both_orders(joined(&[core, pad(6.0), pad(28.0)])) {
        let a = analyze("part", &b, &s).expect("analyze");
        let why = &a.hold_ways[0][0].reason;
        let small = "touch only 6.0 mm of a part that stands 40.0 mm tall";
        assert!(why.contains(small), "{why}");
    }
}

/// The plate of the audit (CamCraftLabs#1202) on its end: its sides are 120 mm apart, too wide for
/// the vise, so the only way is the clamps on a plate. The part then stands 150 mm tall on a foot
/// 25 mm deep: the reason says to check that it cannot tip, as the vise does.
#[test]
fn clamps_on_a_tall_plate_are_warned_to_tip() {
    for b in both_orders(ribbed((150.0, 120.0, 15.0), 5, 3.0, 10.0)) {
        let a = from_the_ends(&b);
        for ways in &a.hold_ways {
            assert_eq!(ways[0].id, "plate_clamps", "{}", ways[0].reason);
            let why = &ways[0].reason;
            assert!(why.contains("120.0 mm apart"), "{why}");
            assert!(
                why.contains(
                    "the part stands 150.0 mm tall on a foot 25.0 mm deep: check that it cannot tip"
                ),
                "{why}"
            );
        }
    }
}
