//! Which pair the jaws close on when several have a fair contact (CamCraftLabs#1084): a pair that
//! fits the vise is not refused for one that does not, a rib across a plate is no better than a
//! boss, and the width of a round part is that of the arc, not of its mesh.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{at, joined};
use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot};
use machinability::plan::{Hold, hold, hold_before};
use machinability::{Analysis, Settings, analyze, reader};

const TOP: V = [0.0, 0.0, 1.0];
const Y: V = [0.0, 1.0, 0.0];
const ENDS: [V; 2] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn from(b: &Brep, directions: &[V], vise_width: f64) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        vise_width,
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
}

/// The part with its faces written in four orders.
fn orders(b: &Brep) -> Vec<Brep> {
    let n = b.faces.len();
    let orders: [Vec<usize>; 4] = [
        (0..n).collect(),
        (0..n).rev().collect(),
        (0..n).map(|k| (k + n / 2) % n).collect(),
        (0..n).map(|k| (k + 1) % n).collect(),
    ];
    let written = |order: &Vec<usize>| {
        let mut b = b.clone();
        b.faces.iter_mut().for_each(|f| f.id = order[f.id]);
        b.faces.sort_by_key(|f| f.id);
        for e in &mut b.edges {
            e.faces.iter_mut().for_each(|f| *f = order[*f]);
        }
        b
    };
    orders.iter().map(written).collect()
}

/// The vise closes along `along`, and the faces are in reach of it.
fn vise_along(b: &Brep, h: &Hold, along: V) -> bool {
    let Hold::Vise { faces } = h else {
        return false;
    };
    let mut normals = faces.iter().map(|f| b.faces[*f].normal);
    normals.all(|n| dot(n, along).abs() > 0.999)
}

/// A plate whose long sides are flat over the middle `flat` mm and set in by 5 mm at the ends.
fn flat_middle((x, y, h): (f64, f64, f64), flat: f64) -> Brep {
    let ends = at((x, y - 10.0, h), (0.0, 0.0, 0.0));
    joined(&[ends, at((flat, y, h), (0.0, 0.0, 0.0))])
}

/// An L plate: a corner `a` by `b` of the plate is cut away.
fn ell((x, y, h): (f64, f64, f64), (a, b): (f64, f64)) -> Brep {
    let long = at((x, y - b, h), (0.0, -b / 2.0, 0.0));
    joined(&[long, at((x - a, y, h), (-a / 2.0, 0.0, 0.0))])
}

/// A plate that fits the vise by its long sides is not told that it needs a larger vise, although
/// the ends, too far apart, have more contact. The first ones are the plates of the review.
#[test]
fn a_plate_that_fits_the_vise_does_not_need_a_larger_one() {
    let (a, b) = ((120.0, 100.0, 25.0), (140.0, 90.0, 20.0));
    let tee = [
        at((120.0, 60.0, 25.0), (0.0, -20.0, 0.0)),
        at((48.0, 100.0, 25.0), (0.0, 0.0, 0.0)),
    ];
    let plates = [
        ("flat 84", flat_middle(a, 84.0), "100.0"),
        ("L 48 x 25", ell(a, (48.0, 25.0)), "100.0"),
        ("L 72 x 25", ell(a, (72.0, 25.0)), "100.0"),
        ("L 84 x 22.5", ell(b, (84.0, 22.5)), "90.0"),
        ("T", joined(&tee), "100.0"),
        ("flat 40", flat_middle(a, 40.0), "100.0"),
        ("L 110 x 22.5", ell(b, (110.0, 22.5)), "90.0"),
    ];
    for (name, plate, gap) in plates {
        for (i, b) in orders(&plate).iter().enumerate() {
            let a = from(b, &[TOP], 101.6);
            let what = format!("{name}, order {i}: {}", a.setup_plan_text);
            assert!(vise_along(b, &a.setup_plan[0].hold, Y), "{what}");
            assert_eq!(a.hold_ways[0][0].id, "vise", "{what}");
            let why = &a.hold_ways[0][0].reason;
            assert!(why.contains(&format!("{gap} mm apart")), "{what}: {why}");
        }
    }
}

/// A low step along the whole part is a place for the jaws: a larger vise is not needed, however
/// much more the ends share.
#[test]
fn a_low_step_along_the_part_is_gripped() {
    let step = [
        at((140.0, 60.0, 5.0), (0.0, 0.0, 0.0)),
        at((140.0, 40.0, 40.0), (0.0, -10.0, 0.0)),
    ];
    let b = joined(&step);
    // Also with the step on top: the plate lies wide enough for its height.
    for d in [TOP, [0.0, 0.0, -1.0]] {
        let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
        assert!(vise_along(&b, &held, Y), "{d:?}: {held:?}");
    }
}

/// The plate of the review, 100 x 60 x 15 with a rib 6 wide and 10 high across the middle of its
/// top, and others: on its end it is gripped by its long sides, not by the rib. The same for an L
/// bracket, whose flange is at the end that it stands on in one of the setups.
#[test]
fn a_rib_across_the_plate_is_no_place_for_the_jaws() {
    let plates = [
        (100.0, 60.0, 15.0),
        (100.0, 60.0, 10.0),
        (80.0, 40.0, 15.0),
        (140.0, 90.0, 20.0),
    ];
    let mut setups = 0;
    for (x, y, h) in plates {
        for wide in [4.0, 6.0, 10.0, 16.0] {
            for flange in [false, true] {
                // A wide flange has a fair share of the contact, low on the part.
                if flange && 2.0 * wide > 0.9 * x * h / y {
                    continue;
                }
                let middle = if flange { (x - wide) / 2.0 } else { 0.0 };
                let rib = at((wide, y, 10.0 + h), (middle, 0.0, 0.0));
                let plate = joined(&[at((x, y, h), (0.0, 0.0, 0.0)), rib]);
                for (i, b) in orders(&plate).iter().enumerate() {
                    for d in ENDS {
                        let held = hold(b, &Mesh::from_brep(b), d, &[], 3.0, 101.6);
                        let what = format!("{x} x {y} x {h}, {wide}, {flange}, {d:?}, {i}");
                        assert!(vise_along(b, &held, Y), "{what}: {held:?}");
                        setups += 1;
                    }
                }
            }
        }
    }
    assert!(setups > 200, "{setups}");
}

/// With the sides too far apart for the vise, or cut by a later setup, the rib is still no way out.
#[test]
fn a_rib_does_not_come_back_for_a_small_vise() {
    let plate = at((150.0, 120.0, 15.0), (0.0, 0.0, 0.0));
    let b = joined(&[plate, at((6.0, 120.0, 25.0), (0.0, 0.0, 0.0))]);
    let wide = hold(&b, &Mesh::from_brep(&b), ENDS[0], &[], 3.0, 101.6);
    let opens = |gap: f64| (gap - 120.0).abs() < 1e-6;
    assert!(
        matches!(wide, Hold::WideVise { gap, .. } if opens(gap)),
        "{wide:?}"
    );
    let long = |f: &&machinability::brep::Face| dot(f.normal, Y).abs() > 0.999;
    let sides: Vec<usize> = b.faces.iter().filter(long).map(|f| f.id).collect();
    let first = hold_before(&b, &Mesh::from_brep(&b), ENDS[0], (&[], &sides), 3.0, 150.0);
    assert_eq!(first, Hold::Stock);
    // Nor does a rib that runs up the plate: the jaws touch 4 or 14 of the 120 mm.
    for rib in [4.0, 14.0] {
        let b = joined(&[plate, at((150.0, rib, 25.0), (0.0, 0.0, 0.0))]);
        let wide = hold(&b, &Mesh::from_brep(&b), ENDS[0], &[], 3.0, 101.6);
        assert!(
            matches!(wide, Hold::WideVise { gap, .. } if opens(gap)),
            "{rib}: {wide:?}"
        );
    }
}

/// Two tabs of 3 x 3 mm far apart are no long contact, and of two pairs with the same opening the
/// one with more contact is gripped.
#[test]
fn stored_parts_are_gripped_where_the_contact_is() {
    let four = [ENDS[0], ENDS[1], Y, [0.0, -1.0, 0.0]];
    let a = from(&part("sheet_holes_channel"), &four, 101.6);
    let back = a.setup_plan.iter().find(|p| p.side == "back");
    let back = back.expect("the setup from the back");
    assert_eq!(back.hold, Hold::Vise { faces: [17, 36] });
    let a = from(&part("odd_hole"), &[TOP], 101.6);
    assert_eq!(a.setup_plan[0].hold, Hold::Vise { faces: [1, 3] });
    let why = &a.hold_ways[0][0].reason;
    assert!(why.contains("40.0 x 20.0 mm"), "{why}");
    // Of three faces in the same two planes, the reason names the two that share the most.
    let a = from(&part("small_features"), &ENDS, 101.6);
    let why = &a.hold_ways[0][0].reason;
    assert!(why.contains("19.7 x 60.0 mm"), "{why}");
}

/// The mesh of a disc is narrower between two chords than the disc: the reason gives the disc. A
/// flat on it is where the mesh has it.
#[test]
fn the_width_of_a_round_part_is_that_of_the_arc() {
    for d in [30.0, 50.0, 60.0, 120.0, 200.0] {
        let bar = shapes::disc(d, 20.0);
        // Too wide for one vise, not for the other.
        for (vise, way) in [(25.0, "plate_clamps"), (250.0, "soft_jaws")] {
            let a = from(&bar, &[TOP], vise);
            let way = a.hold_ways[0].iter().find(|w| w.id == way).expect(way);
            let want = format!("{d:.1} mm");
            assert!(way.reason.contains(&want), "D{d}: {}", way.reason);
        }
    }
    let flat = shapes::flats(60.0, 20.0, 20.0, (1, 60.0));
    let a = from(&flat, &[TOP], 25.0);
    let clamps = a.hold_ways[0].iter().find(|w| w.id == "plate_clamps");
    let why = &clamps.expect("clamps").reason;
    // The flat lies 30 x cos(30 degrees) from the middle.
    assert!(why.contains("56.0 mm"), "{why}");
}
