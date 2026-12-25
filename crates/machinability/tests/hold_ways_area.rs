//! The contact of the vise jaws is the area where the two faces lie opposite each other, not the box
//! round it (CamCraftLabs#1084): the tips of thin crossed ribs are no place for the jaws, the reason
//! gives the area, and it says when the jaws touch little of a tall part.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{Box3, at, joined};
use common::{data, transform};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, cross, dot, unit};
use machinability::holdways::advices;
use machinability::plan::{Hold, Setup, hold, hold_before};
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
                            let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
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
            let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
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

/// A turn about the unit vector `a` (Rodrigues' formula).
fn turn(a: V, degrees: f64) -> impl Fn(V) -> V + Copy {
    let (sin, cos) = degrees.to_radians().sin_cos();
    move |p: V| {
        let (k, x) = (dot(a, p) * (1.0 - cos), cross(a, p));
        [0, 1, 2].map(|i| p[i] * cos + x[i] * sin + a[i] * k)
    }
}

/// The turns of the review: straight, about z, and about z and then x.
const TURNS: [(f64, f64); 4] = [(0.0, 0.0), (7.0, 0.0), (30.0, 0.0), (17.0, 23.0)];

/// `tray971_low` and the tool `directions` turned together, with the stock faces cut: the analysis
/// and the place in the plan of the setup from the back.
fn tray(directions: &[V], (z, x): (f64, f64)) -> (Analysis, usize) {
    let to = |p: V| turn(ENDS[0], x)(turn([0.0, 0.0, 1.0], z)(p));
    let s = Settings {
        directions: directions.iter().map(|d| to(*d)).collect(),
        machine_stock_faces: true,
        ..Settings::default()
    };
    let b = transform(&part("../mold/test-parts/tray971_low"), to, false);
    let a = analyze("part", &b, &s).expect("analyze");
    let back = |p: &Setup| dot(p.direction, to(Y)) > 0.999;
    let i = a.setup_plan.iter().position(back).expect("back");
    (a, i)
}

fn ids(a: &Analysis, i: usize) -> Vec<&str> {
    a.hold_ways[i].iter().map(|w| w.id.as_str()).collect()
}

/// The bottom pad of the tray (face 4) lies under the hole of its top rim (face 8): the two share no
/// area, so jaws on them would press on air and twist the part (CamCraftLabs#1201). They touch along
/// a line, where rounding decides when the part is turned: the answer is the same however it lies.
#[test]
fn faces_that_do_not_lie_opposite_are_no_pair() {
    let four = [ENDS[0], ENDS[1], Y, [0.0, -1.0, 0.0]];
    for turned in TURNS {
        let (a, i) = tray(&four, turned);
        assert_eq!(a.setup_plan[i].hold, Hold::None, "{turned:?}");
        assert_eq!(ids(&a, i), ["soft_jaws"], "{turned:?}");
    }
}

/// With the sides before the top and the bottom, the back is cut first, and later setups cut the pad
/// and the rim: the block is still there, and jaws close on it wherever the finished faces will lie.
/// The line of the plan and the advice both say so, and no finding says that nothing holds the part.
/// The same plan, turned with the part, is held the same way.
#[test]
fn faces_still_in_the_stock_need_not_lie_opposite() {
    let (up, down) = ([0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
    let six = [ENDS[0], ENDS[1], Y, [0.0, -1.0, 0.0], up, down];
    let (a, i) = tray(&six, TURNS[0]);
    let plan = &a.setup_plan;
    assert_eq!((i, &plan[i].hold), (0, &Hold::Stock));
    assert_eq!(ids(&a, i), ["raw_stock"]);
    let mut all = a.report.findings.iter();
    assert!(all.all(|f| f.rule_id != "MACH-HOLD"));

    let later: Vec<usize> = plan[1..].iter().flat_map(|p| p.faces.clone()).collect();
    assert!(later.contains(&4) && later.contains(&8), "{later:?}");
    let s = Settings::default();
    for (z, x) in TURNS {
        let to = |p: V| turn(ENDS[0], x)(turn(up, z)(p));
        let b = transform(&part("../mold/test-parts/tray971_low"), to, false);
        let cut = (&plan[0].faces[..], &later[..]);
        let held = hold_before(
            &b,
            &Mesh::from_brep(&b),
            to(Y),
            cut,
            s.min_grip,
            s.vise_width,
        );
        assert_eq!(held, Hold::Stock, "{z} {x}");
        let mut turned = plan.clone();
        for p in &mut turned {
            p.direction = to(p.direction);
        }
        let ways = advices(&b, &Mesh::from_brep(&b), &turned, &s).expect("advices");
        assert_eq!(ways[0][0].id, "raw_stock", "{z} {x}: {:?}", ways[0]);
    }
}

/// A plate with a pocket of 40 x 40 mm over a boss of 40 x 40 mm: the rim of the pocket and the end
/// of the boss touch along four lines when seen from above, however the part is turned.
#[test]
fn a_boss_under_a_pocket_of_its_size_is_no_pair_however_it_is_turned() {
    let mut boxes = vec![
        at((100.0, 100.0, 10.0), (0.0, 0.0, 10.0)),
        at((40.0, 40.0, 10.0), MIDDLE),
    ];
    for off in [-35.0, 35.0] {
        boxes.push(at((30.0, 100.0, 10.0), (off, 0.0, 20.0)));
        boxes.push(at((100.0, 30.0, 10.0), (0.0, off, 20.0)));
    }
    let b = joined(&boxes);
    let sides = b.faces.iter().filter(|f| dot(f.normal, Y).abs() > 0.999);
    let cut: Vec<usize> = sides.map(|f| f.id).collect();
    for axis in [[0.0, 0.0, 1.0], ENDS[0], unit([1.0, 2.0, 3.0])] {
        for k in 0..48 {
            let to = turn(axis, 7.5 * f64::from(k));
            let turned = transform(&b, to, false);
            let held = hold(
                &turned,
                &Mesh::from_brep(&turned),
                to(ENDS[0]),
                &cut,
                3.0,
                101.6,
            );
            assert!(!matches!(held, Hold::Vise { .. }), "{axis:?} {k}: {held:?}");
        }
    }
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
                    let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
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
            let held = hold(&written, &Mesh::from_brep(&written), d, &[], 3.0, 101.6);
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
