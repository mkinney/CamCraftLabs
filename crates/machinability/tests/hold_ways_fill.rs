//! Sides of a plate that fill little of the box round them stay the grip (CamCraftLabs#1262): the tips
//! of ribs and a boss fill theirs better, and do not take the jaws from them.
//! Provenance: our own test.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{Box3, at, joined};
use common::transform;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot};
use machinability::plan::{Hold, hold};

const Y: V = [0.0, 1.0, 0.0];
const ENDS: [V; 2] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
const MIDDLE: (f64, f64, f64) = (0.0, 0.0, 0.0);

/// The vise closes on the sides (along Y) from both ends, also when the part is turned about Z.
fn held_by_the_sides(boxes: &[Box3], what: &str) {
    let b: Brep = joined(boxes);
    let (sin, cos) = 17.0_f64.to_radians().sin_cos();
    let about = move |p: V| [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos, p[2]];
    let same = |p: V| p;
    let turns: [&dyn Fn(V) -> V; 2] = [&same, &about];
    for to in turns {
        let b = transform(&b, to, false);
        for d in ENDS {
            let held = hold(&b, &Mesh::from_brep(&b), to(d), &[], 3.0, 101.6);
            let Hold::Vise { faces } = held else {
                panic!("{what} {d:?}: {held:?}");
            };
            let mut normals = faces.iter().map(|f| b.faces[*f].normal);
            let sides = normals.all(|n| dot(n, to(Y)).abs() > 0.999);
            assert!(sides, "{what} {d:?}: {faces:?}");
        }
    }
}

/// The plate of CamCraftLabs#1202 with ribs that do not meet in the middle: each rib tip is a full
/// strip, but the strips together are mostly air.
#[test]
fn parted_crossed_ribs_are_not_gripped() {
    let plates = [
        (95.0, 95.0, 6.0),
        (80.0, 80.0, 5.0),
        (100.0, 100.0, 8.0),
        (100.0, 80.0, 10.0),
    ];
    for (x, y, h) in plates {
        for wide in [4.0, 5.0] {
            for gap in [6.0, 10.0, 16.0] {
                let mut boxes = vec![at((x, y, h), MIDDLE)];
                for side in [-1.0, 1.0] {
                    let (a, b) = ((x - gap) / 2.0, (y - gap) / 2.0);
                    boxes.push(at((a, wide, h + 8.0), (side * (x - a) / 2.0, 0.0, 0.0)));
                    boxes.push(at((wide, b, h + 8.0), (0.0, side * (y - b) / 2.0, 0.0)));
                }
                held_by_the_sides(&boxes, &format!("{x} x {y} x {h}, {wide}, {gap}"));
            }
        }
    }
}

/// One rib across the middle of a plate on its end: its tip is one full strip with more contact than the
/// sides, halfway up the part. The sides fill less than half of their box and touch the whole height.
#[test]
fn the_tip_of_one_rib_is_not_gripped() {
    let plates = [
        ((95.0, 95.0, 6.0), (10.0, 8.0)),
        ((95.0, 95.0, 6.0), (8.0, 8.0)),
        ((80.0, 80.0, 5.0), (8.0, 10.0)),
        ((100.0, 80.0, 8.0), (12.0, 12.0)),
    ];
    for ((x, y, h), (wide, high)) in plates {
        let boxes = [at((x, y, h), MIDDLE), at((wide, y, h + high), MIDDLE)];
        held_by_the_sides(&boxes, &format!("{x} x {y} x {h}, {wide} x {high}"));
    }
}

/// A plate on its end with a boss in the middle: a small step at one corner leaves the sides solid, so
/// they keep the count against a boss that fills all of its box.
#[test]
fn a_small_step_does_not_take_the_count_from_solid_sides() {
    let plates = [
        ((100.0, 100.0, 8.0), 32.0),
        ((100.0, 80.0, 10.0), 36.0),
        ((100.0, 80.0, 12.0), 40.0),
        ((150.0, 90.0, 10.0), 44.0),
    ];
    for ((x, y, h), boss) in plates {
        for step in [0.0, 2.0] {
            let mut boxes = vec![
                at((x, y - 2.0 * step, h), MIDDLE),
                at((boss, boss, h + 10.0), MIDDLE),
            ];
            if step > 0.0 {
                // The strips along both sides: one of them is `step` lower at one end.
                let off = (y - step) / 2.0;
                boxes.push(at((x, step, h), (0.0, -off, 0.0)));
                boxes.push(at((x - step, step, h), (-step / 2.0, off, 0.0)));
                boxes.push(at((x, step, h - step), (0.0, off, 0.0)));
            }
            held_by_the_sides(&boxes, &format!("{x} x {y} x {h}, {boss}, {step}"));
        }
    }
}
