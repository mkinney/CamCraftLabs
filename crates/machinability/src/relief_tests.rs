//! Tests of the corner relief's plane geometry (CamCraftLabs#1285). The made-up parts with a
//! square part in their pockets are in crates/machinability-plugin/tests/relieve.rs.

use super::*;

/// The area of a circle of radius `r` through the corner point that lies outside the corner of
/// `angle`, counted on a fine grid.
fn counted(shape: Shape, r: f64, angle: f64) -> f64 {
    // The first wall lies along X, the pocket above it; the second one goes up at `angle`.
    let centre = match shape {
        Shape::Diagonal => [r * (angle / 2.0).cos(), r * (angle / 2.0).sin()],
        // The second wall is tangent: the centre is square to it.
        Shape::Side => [r * angle.sin(), -r * angle.cos()],
    };
    let n = 1500;
    let cell = 2.0 * r / f64::from(n);
    let mut hits = 0_u32;
    for i in 0..n {
        for j in 0..n {
            let (x, y) = (
                cell * (f64::from(i) + 0.5) - r,
                cell * (f64::from(j) + 0.5) - r,
            );
            if x * x + y * y > r * r {
                continue;
            }
            let turn = (y + centre[1]).atan2(x + centre[0]);
            if !(0.0..=angle).contains(&turn) {
                hits += 1;
            }
        }
    }
    f64::from(hits) * cell * cell
}

#[test]
fn the_cut_area_is_the_circle_outside_the_corner() {
    for degrees in [89.0, 90.0, 91.0_f64] {
        for shape in [Shape::Diagonal, Shape::Side] {
            let a = degrees.to_radians();
            let (got, want) = (cut_area(shape, 3.9, a), counted(shape, 3.9, a));
            assert!(
                (got - want).abs() < 5e-3 * want,
                "{shape:?} {degrees}: {got} vs {want}"
            );
        }
    }
    // At 90 degrees, the numbers of the doc comment.
    let (d, s) = (
        cut_area(Shape::Diagonal, 2.0, FRAC_PI_2),
        cut_area(Shape::Side, 2.0, FRAC_PI_2),
    );
    assert!((d - 4.0 * (FRAC_PI_2 - 1.0)).abs() < 1e-12);
    assert!((s - 4.0 * FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn a_relief_takes_its_chord_of_a_wall() {
    let half = 2.0_f64.sqrt() * 3.9;
    assert!((chord(Shape::Diagonal, 3.9, FRAC_PI_2) - half).abs() < 1e-12);
    assert!((chord(Shape::Side, 3.9, FRAC_PI_2) - 7.8).abs() < 1e-12);
}

/// The radius of the round while the smallest tool reaches the depth, and that of the smallest
/// common cutter that does where it is too short.
#[test]
fn the_radius_is_that_of_the_smallest_cutter_that_reaches_the_depth() {
    let s = Settings::default();
    let reach = s.max_depth_ratio * 2.0 * s.tool_min_radius;
    let round = fix::default_radius(&s);
    assert!((radius_for(8.0, &s).expect("reaches") - round).abs() < 1e-12);
    assert!((radius_for(reach, &s).expect("reaches") - round).abs() < 1e-12);
    let deeper = radius_for(reach + 1.0, &s).expect("a longer cutter");
    assert!(deeper > round);
    // The cutter is deep enough: its diameter is 2 r / 1.3.
    assert!(s.max_depth_ratio * 2.0 * deeper / RADIUS_FACTOR >= reach + 1.0);
    assert_eq!(radius_for(1000.0, &s), None);
}

fn relief(radius: f64) -> Relief {
    Relief {
        number: 1,
        at: [0.0; 3],
        shape: Shape::Side,
        walls: [4, 5],
        radius,
        depth: 8.0,
        base: [1.0, 2.0, 12.0],
        axis: [0.0, 0.0, 1.0],
        height: 9.0,
        removed: 10.0,
        body: 0,
    }
}

/// The lengths carry their unit: a plain number would be inches in an inch design.
#[test]
fn a_command_is_one_cylinder_cut_with_its_unit_and_its_body() {
    let one = command(&relief(3.9), None);
    assert_eq!(one["command"], "solid.cylinder");
    assert_eq!(one["params"]["radius"], "3.9mm");
    assert_eq!(one["params"]["height"], "9mm");
    assert_eq!(one["params"]["operation"], "cut");
    assert!(one["params"].get("targets").is_none());
    let named = command(&relief(3.9), Some("Block"));
    assert_eq!(named["params"]["targets"], json!(["Block"]));
}

#[test]
fn a_message_says_one_radius_or_the_range_and_the_cost() {
    assert_eq!(radii(&[relief(3.9), relief(3.9)]), "3.90");
    assert_eq!(radii(&[relief(3.9), relief(5.2)]), "3.90-5.20");
    let w = words(&relief(3.9));
    assert!(
        w.contains("in face 4") && w.contains("face 5 stays whole"),
        "{w}"
    );
    assert!(
        w.contains("can be seen") && w.contains("weakens a thin corner"),
        "{w}"
    );
}
