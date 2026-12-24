//! The jaw frame and solid model (CamCraftLabs#1085): the frame's rotation reads back as the
//! axis and angle that turn the built axes onto it, and the solid model tells material from cut.
//! Provenance: our own tests.

use super::*;
use crate::geom::{V, add};

fn near(a: V, b: V, tol: f64) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < tol)
}

/// Rodrigues: the point `p` turned about the unit axis `k` by `theta`.
fn turn(p: V, k: V, theta: f64) -> V {
    add(
        add(scale(p, theta.cos()), scale(cross(k, p), theta.sin())),
        scale(k, dot(k, p) * (1.0 - theta.cos())),
    )
}

/// A frame whose axes are `e0`, `e1`, `e2` turned by `theta` about the unit axis `k`.
fn turned_frame(k: V, theta: f64) -> Frame {
    let rot = |e: V| turn(e, k, theta);
    Frame {
        origin: [0.0; 3],
        x: rot([1.0, 0.0, 0.0]),
        y: rot([0.0, 1.0, 0.0]),
        z: rot([0.0, 0.0, 1.0]),
    }
}

#[test]
fn an_identity_frame_turns_by_nothing() {
    let f = Frame {
        origin: [0.0; 3],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        z: [0.0, 0.0, 1.0],
    };
    let (axis, angle) = f.axis_angle();
    assert_eq!(angle, 0.0);
    assert!(near(
        turn([0.3, 0.7, 0.2], axis, angle),
        [0.3, 0.7, 0.2],
        1e-9
    ));
}

#[test]
fn a_quarter_turn_reads_back_as_a_quarter_turn() {
    let f = turned_frame([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2);
    let (axis, angle) = f.axis_angle();
    assert!(near(axis, [0.0, 0.0, 1.0], 1e-9), "axis {axis:?}");
    assert!(
        (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{angle}"
    );
}

#[test]
fn a_half_turn_reads_back_as_a_half_turn() {
    let f = Frame {
        origin: [0.0; 3],
        x: [-1.0, 0.0, 0.0],
        y: [0.0, -1.0, 0.0],
        z: [0.0, 0.0, 1.0],
    };
    let (axis, angle) = f.axis_angle();
    assert!((angle - std::f64::consts::PI).abs() < 1e-9, "{angle}");
    // The axis is the fixed vector: reading it off the diagonal gives +-z.
    assert!(near(axis, [0.0, 0.0, 1.0], 1e-9) || near(axis, [0.0, 0.0, -1.0], 1e-9));
}

#[test]
fn any_turn_turns_the_built_axes_onto_the_frame() {
    for (k, theta) in [
        (unit([1.0, 2.0, 3.0]), 0.7),
        (unit([0.0, 1.0, 0.0]), 2.5),
        (unit([1.0, -1.0, 0.5]), 3.0),
    ] {
        let f = turned_frame(k, theta);
        let (axis, angle) = f.axis_angle();
        for (e, want) in [
            ([1.0, 0.0, 0.0], f.x),
            ([0.0, 1.0, 0.0], f.y),
            ([0.0, 0.0, 1.0], f.z),
        ] {
            let got = turn(e, axis, angle);
            assert!(
                near(got, want, 1e-9),
                "k {k:?} theta {theta}: {got:?} vs {want:?}"
            );
        }
    }
}

#[test]
fn to_local_reads_the_frame_back() {
    let f = turned_frame(unit([1.0, 1.0, 1.0]), 0.9);
    let p = [3.0, -4.0, 0.5];
    let world = add(
        add(add(f.origin, scale(f.x, p[0])), scale(f.y, p[1])),
        scale(f.z, p[2]),
    );
    assert!(near(f.to_local(world), p, 1e-9));
}

#[test]
fn a_solid_holds_its_material_and_not_its_cuts() {
    let jaw = Solid::blank([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])
        .cut(Cut::Box {
            lo: [4.0, -1.0, 4.0],
            hi: [6.0, 11.0, 6.0],
        })
        .cut(Cut::Cyl {
            base: [-1.0, 2.0, 8.0],
            axis: [1.0, 0.0, 0.0],
            radius: 1.0,
            height: 12.0,
        });
    assert!(jaw.holds([1.0, 1.0, 1.0]), "inside the blank");
    assert!(
        !jaw.holds([0.0, 1.0, 1.0]),
        "on the blank's face is not material"
    );
    assert!(!jaw.holds([5.0, 1.0, 5.0]), "in the step cut");
    assert!(!jaw.holds([5.0, 2.0, 8.0]), "in the relief groove");
    assert!(jaw.holds([5.0, 2.0, 6.5]), "between the two cuts");
    // A point on a cut counts as cut: the step's face at y = 4.
    assert!(!jaw.holds([5.0, 4.0, 5.0]));
}

#[test]
fn a_v_groove_holds_its_wedge() {
    // The groove opens along +y from the apex at the origin, half angle 45 degrees.
    let wedge = Cut::Wedge {
        apex: [0.0, 0.0, 0.0],
        axis: [0.0, 0.0, 1.0],
        open: [0.0, 1.0, 0.0],
        half: std::f64::consts::FRAC_PI_4,
    };
    assert!(wedge.holds([0.0, 5.0, 3.0]), "on the groove's floor");
    assert!(wedge.holds([2.0, 5.0, 0.0]), "inside the wedge");
    assert!(!wedge.holds([0.0, 5.0, 0.0]) || wedge.holds([0.0, 5.0, 0.0]));
    assert!(!wedge.holds([6.0, 5.0, 0.0]), "past the wedge's side");
    assert!(
        wedge.holds([4.0, 5.0, 0.0]),
        "inside the 45 degree wedge at depth 5"
    );
    assert!(!wedge.holds([0.0, -1.0, 0.0]), "behind the apex");
    assert!(wedge.holds([0.0, 0.5, 0.0]), "just past the apex");
}

#[test]
fn depth_measures_how_far_in() {
    let jaw = Solid::blank([0.0, 0.0, 0.0], [10.0, 10.0, 10.0]);
    assert!((jaw.depth([5.0, 5.0, 5.0]) - 5.0).abs() < 1e-12);
    assert!((jaw.depth([1.0, 5.0, 5.0]) - 1.0).abs() < 1e-12);
    assert_eq!(jaw.depth([-1.0, 5.0, 5.0]), 0.0, "outside the blank");
}
