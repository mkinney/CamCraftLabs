//! Jaws do not close on two thin walls with air between them when another pair has material from jaw
//! to jaw (CamCraftLabs#1084): housings, bridges, U-brackets and heat sinks. The lands between the
//! grooves of one side count together when the reason says how much the jaws touch.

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

const X: [V; 2] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
const Y: [V; 2] = [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]];
const Z: [V; 2] = [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
const MIDDLE: V3 = (0.0, 0.0, 0.0);
type V3 = (f64, f64, f64);

fn from(b: &Brep, directions: &[V]) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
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

/// The jaws close along `along`.
fn vise_along(b: &Brep, h: &Hold, along: V) -> bool {
    let Hold::Vise { faces } = h else {
        return false;
    };
    let mut normals = faces.iter().map(|f| b.faces[*f].normal);
    normals.all(|n| dot(n, along).abs() > 0.999)
}

/// Two walls `wall` thick across X at the ends, over the whole height, and a plate as thick at `z`.
fn walls((x, y, h): V3, wall: f64, z: f64) -> [Box3; 3] {
    let end = |side: f64| at((wall, y, h), (side * (x - wall) / 2.0, 0.0, 0.0));
    [at((x, y, wall), (0.0, 0.0, z)), end(1.0), end(-1.0)]
}

/// The stored parts of the review: their walls are 0.5 to 2 mm thick, and the jaws close on the
/// faces that have the walls or the web upright between them.
#[test]
fn stored_parts_are_not_gripped_across_thin_walls() {
    let cases = [
        ("mold/examples/housing-side-hole", X, [0, 5], "20.0"),
        ("mold/examples/housing-side-hole", Y, [0, 5], "20.0"),
        ("machinability/parts/sheet_bracket", X, [0, 1], "30.0"),
        ("machinability/parts/sheet_bracket", Y, [0, 1], "30.0"),
        ("mold/parts/draft", X, [0, 4], "20.0"),
        ("mold/parts/draft", Y, [0, 4], "20.0"),
        ("mold/parts/undercut", X, [0, 4], "20.0"),
        ("mold/parts/undercut", Y, [0, 4], "20.0"),
        ("mold/parts/wall", X, [0, 4], "10.0"),
        ("mold/parts/wall", Y, [0, 4], "10.0"),
    ];
    for (name, directions, faces, gap) in cases {
        let b = reader::load(&data(&format!("../{name}.brep.json"))).expect("load");
        let a = from(&b, &directions);
        assert!(!a.setup_plan.is_empty(), "{name}");
        for (p, ways) in a.setup_plan.iter().zip(&a.hold_ways) {
            assert_eq!(p.hold, Hold::Vise { faces }, "{name} {}", p.side);
            let why = &ways[0].reason;
            assert!(why.contains(&format!("{gap} mm apart")), "{name}: {why}");
        }
    }
}

/// The bridge of the review, on two legs, in both orders of the faces: held by the sides that have
/// material all the way across, 50 mm apart, not by the legs, 100 mm apart.
#[test]
fn a_bridge_is_not_held_by_its_legs() {
    for size in [(100.0, 50.0, 30.0), (80.0, 40.0, 25.0), (60.0, 40.0, 40.0)] {
        for wall in [2.0, 6.0, 10.0] {
            for b in both_orders(joined(&walls(size, wall, size.2 - wall))) {
                let a = from(&b, &Z[..1]);
                let what = format!("{size:?} {wall}: {}", a.setup_plan_text);
                assert!(vise_along(&b, &a.setup_plan[0].hold, Y[0]), "{what}");
                let why = &a.hold_ways[0][0].reason;
                let gap = format!("{:.1} mm apart", size.1);
                assert!(why.contains(&gap), "{what}: {why}");
            }
        }
    }
}

/// The U-bracket of the review fits the vise by its sides, 80 mm apart: it does not need one that
/// opens to 120 mm. One that is narrower across its walls is held by its sides too.
#[test]
fn a_u_bracket_is_held_by_its_solid_sides() {
    for size in [(120.0, 80.0, 50.0), (100.0, 60.0, 40.0), (40.0, 80.0, 50.0)] {
        for wall in [2.0, 4.0, 6.0] {
            for b in both_orders(joined(&walls(size, wall, 0.0))) {
                let a = from(&b, &Z[..1]);
                let what = format!("{size:?} {wall}: {}", a.setup_plan_text);
                assert!(vise_along(&b, &a.setup_plan[0].hold, Y[0]), "{what}");
                assert_eq!(a.hold_ways[0][0].id, "vise", "{what}");
            }
        }
    }
}

/// A heat sink is not held by its two outer fins, up or down: also not when 4 mm fins fill more than
/// half of the way between the jaws.
#[test]
fn a_heat_sink_is_not_held_by_its_outer_fins() {
    for ((x, y, h), fins) in [((100.0, 80.0, 30.0), 11), ((50.0, 100.0, 30.0), 6)] {
        for thick in [2.0, 4.0] {
            let step = (x - thick) / f64::from(fins - 1);
            let fin = |i: i32| {
                let cx = (thick - x) / 2.0 + f64::from(i) * step;
                at((thick, y, h), (cx, 0.0, 0.0))
            };
            let mut sink = vec![at((x, y, 6.0), MIDDLE)];
            sink.extend((0..fins).map(fin));
            for b in both_orders(joined(&sink)) {
                for d in Z {
                    let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
                    let what = format!("{x} x {y} x {h}, {thick}, {d:?}: {held:?}");
                    assert!(vise_along(&b, &held, Y[0]), "{what}");
                }
            }
        }
    }
}

/// An open box has no pair with material from jaw to jaw when it lies flat: it keeps its vise. A small
/// boss under it is no better place when it stands on its end.
#[test]
fn an_open_box_keeps_its_vise() {
    let (x, y, h, wall) = (100.0, 60.0, 30.0, 4.0);
    let side = |s: f64| at((x, wall, h), (0.0, s * (y - wall) / 2.0, 0.0));
    let mut open = walls((x, y, h), wall, 0.0).to_vec();
    open.extend([side(1.0), side(-1.0)]);
    for b in both_orders(joined(&open)) {
        let held = hold(&b, &Mesh::from_brep(&b), Z[0], &[], 3.0, 101.6);
        assert!(vise_along(&b, &held, Y[0]), "{held:?}");
    }
    open.push(at((8.0, 8.0, 8.0), (0.0, 0.0, -8.0)));
    for b in both_orders(joined(&open)) {
        for d in X {
            let Hold::Vise { faces } = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6) else {
                panic!("no vise");
            };
            assert!(faces.iter().all(|f| b.faces[*f].area > 100.0), "{faces:?}");
        }
    }
}

/// Grooves across the top and the bottom of a plate, or in its long sides, part each side into lands.
/// The jaws touch all of them, from 0 to 100 mm: no words about a small grip.
#[test]
fn the_lands_between_grooves_count_together() {
    for h in [20.0, 70.0] {
        for grooves in [5, 7] {
            let land = (100.0 - 4.0 * f64::from(grooves)) / f64::from(grooves + 1);
            let block = |i: i32| {
                let cx = (land - 100.0) / 2.0 + f64::from(i) * (land + 4.0);
                if h < 60.0 {
                    at((land, 60.0, h), (cx, 0.0, 0.0))
                } else {
                    at((land, h, 60.0), (cx, 0.0, 0.0))
                }
            };
            let core = if h < 60.0 {
                at((100.0, 60.0, h - 6.0), (0.0, 0.0, 3.0))
            } else {
                at((100.0, h - 6.0, 60.0), MIDDLE)
            };
            let mut part = vec![core];
            part.extend((0..=grooves).map(block));
            for b in both_orders(joined(&part)) {
                let a = from(&b, &X);
                for ways in &a.hold_ways {
                    let why = &ways[0].reason;
                    assert!(why.contains("mm apart that share"), "{why}");
                    assert!(!why.contains("touch only"), "{h} {grooves}: {why}");
                }
            }
        }
    }
}

/// Air between the jaws alone does not make a pair a bad one: a plate with a thin rim is held by the
/// edges of the plate, and a mold half with a channel through it still fits the vise.
#[test]
fn a_solid_plate_or_block_is_not_taken_for_thin_walls() {
    let (x, y) = (100.0, 60.0);
    for (rim, tall) in [(2.0, 10.0), (3.0, 10.0), (2.0, 20.0)] {
        let h = 15.0 + tall;
        let side = |s: f64| at((x, rim, h), (0.0, s * (y - rim) / 2.0, 0.0));
        let end = |s: f64| at((rim, y, h), (s * (x - rim) / 2.0, 0.0, 0.0));
        let plate = at((x, y, 15.0), MIDDLE);
        let rimmed = joined(&[plate, side(1.0), side(-1.0), end(1.0), end(-1.0)]);
        for b in both_orders(rimmed) {
            for d in X {
                let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
                assert!(vise_along(&b, &held, Y[0]), "{rim} x {tall}: {held:?}");
            }
        }
    }
    let half = data("../mold/make/clean-morgan.halves.brep.json");
    let b = reader::load(&half).expect("load");
    for d in Y {
        let held = hold(&b, &Mesh::from_brep(&b), d, &[], 3.0, 101.6);
        assert!(matches!(held, Hold::Vise { .. }), "{d:?}: {held:?}");
    }
}
