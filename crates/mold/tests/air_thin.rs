//! The trapped air of thin ribs and slots, turned against the check's grid and poured on a slant
//! (CamCraftLabs#961), against the volume by hand.
//! Provenance: our own parts. The first case is the one of the review of the pull request #1109.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use machinability::brep::Brep;
use mold::air::{Air, AirSettings, Pour, air};

/// A plate 200 x 80 x 3 mm with an end wall 20 mm high, the opening, and a rib across it.
fn ribbed(x: f64, thick: f64, high: f64) -> Brep {
    cut_box(
        [200.0, 80.0, 20.0],
        &[
            ([3.0, 0.0, 3.0], [x, 80.0, 20.0]),
            ([x, 0.0, 3.0 + high], [x + thick, 80.0, 20.0]),
            ([x + thick, 0.0, 3.0], [200.0, 80.0, 20.0]),
        ],
    )
}

fn spun(p: P, degrees: f64) -> P {
    let (s, c) = degrees.to_radians().sin_cos();
    [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]
}

/// Turns the part and the direction of the filling together about Z, so that the air stays the
/// same.
fn check(mut b: Brep, fill_up: P, degrees: f64) -> Air {
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = spun(*p, degrees);
    }
    let s = AirSettings {
        silicone_up: UP,
        fill_up: Some(spun(fill_up, degrees)),
        pressure_bar: None,
    };
    air(&mold::rules::rules().expect("rules"), &b, &s).expect("a closed part")
}

/// One pocket, as wide as `thick` to within one step of the grid. `area` is its size seen along
/// its width, in mm2.
fn one_pocket(p: &Pour, thick: f64, area: f64, name: &str) {
    assert_eq!(p.pockets.len(), 1, "{name}: {p:?}");
    let wide = p.pockets[0].volume_cm3 * 1000.0 / area;
    assert!((wide - thick).abs() < p.step_mm, "{name}: {wide} mm wide");
}

#[test]
fn a_rib_keeps_its_air_when_the_part_is_turned() {
    // The rib's top also joins a small step of the slanting plate at its foot.
    for degrees in [0.0, 45.0] {
        let a = check(ribbed(127.2, 2.5, 12.85), [-0.001, 0.028, 1.0], degrees);
        let area = 80.0 * (12.85 - 0.028 * 40.0);
        one_pocket(&a.fill, 2.5, area, &format!("{degrees}"));
    }
}

#[test]
fn a_rib_little_wider_than_the_grid_is_one_room_at_every_angle() {
    // Between 1 and 1.4 steps of the grid (1 mm here), the columns in the rib are neighbours only
    // across the corners of the grid.
    for thick in [1.15, 1.4, 1.9] {
        for degrees in [0.0, 10.0, 20.0, 30.0, 45.0, 70.0] {
            for (fill_up, high) in [(UP, 12.0), ([-0.01, 0.02, 1.0], 11.2)] {
                let a = check(ribbed(60.3, thick, 12.0), fill_up, degrees);
                let name = format!("{thick} mm, {degrees} degrees, {fill_up:?}");
                one_pocket(&a.fill, thick, 80.0 * high, &name);
            }
        }
    }
}

#[test]
fn a_rib_on_a_slope_that_is_drawn_into_the_part_keeps_its_air() {
    // Place, thickness and height of the rib, the angle, and the slope along X and Y. In the first
    // the column at the highest corner stands on the diagonal of the face below, and with these
    // digits round-off put it outside both triangles there. In the others the corner also joins a
    // small step of the plate.
    let ribs = [
        (
            51.4519900130108,
            1.6595257055480035,
            9.545679750386626,
            45.73944349307567,
            [-0.0480645100492984, 0.011539686117321257],
        ),
        (
            50.28103,
            2.15386,
            8.03515,
            64.62574,
            [-0.0165455, -0.0572115],
        ),
        (
            62.05812,
            2.76359,
            12.20686,
            65.34420,
            [-0.0055436, -0.0318991],
        ),
        (
            118.90636,
            1.79252,
            6.01301,
            26.45075,
            [-0.0094026, 0.0523544],
        ),
    ];
    for (x, thick, high, degrees, slope) in ribs {
        let mut b = ribbed(x, thick, high);
        for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
            p[2] += slope[0] * p[0] + slope[1] * p[1];
        }
        let a = check(b, UP, degrees);
        let area = 80.0 * (high - slope[1].abs() * 40.0 - slope[0].abs() * thick / 2.0);
        one_pocket(&a.fill, thick, area, &format!("rib at {x}"));
    }
}

#[test]
fn a_turned_slot_in_the_master_keeps_its_air() {
    // It opens downward: 60 x 12 mm, and as wide as the rib above.
    for thick in [1.15, 1.9] {
        for degrees in [0.0, 20.0, 45.0] {
            let slot = ([70.0, 40.0, 0.0], [130.0, 40.0 + thick, 12.0]);
            let a = check(cut_box([200.0, 80.0, 20.0], &[slot]), UP, degrees);
            let name = format!("{thick} mm, {degrees} degrees");
            one_pocket(&a.silicone, thick, 60.0 * 12.0, &name);
            assert!(a.fill.pockets.is_empty(), "{name}: {:?}", a.fill);
        }
    }
}

#[test]
fn a_thin_wall_across_the_corners_of_the_grid_still_parts_two_rooms() {
    // Two pockets that open downward, 0.2 mm apart, turned so that the wall runs from corner to
    // corner. One has a hole up through the part, so only the other keeps its air.
    let cuts = [
        ([60.0, 20.0, 0.0], [90.0, 60.0, 12.0]),
        ([90.2, 20.0, 0.0], [120.0, 60.0, 12.0]),
        ([70.0, 30.0, 0.0], [80.0, 40.0, 20.0]),
    ];
    for degrees in [0.0, 20.0, 45.0] {
        let a = check(cut_box([200.0, 80.0, 20.0], &cuts), UP, degrees);
        one_pocket(&a.silicone, 29.8, 40.0 * 12.0, &format!("{degrees}"));
    }
}
