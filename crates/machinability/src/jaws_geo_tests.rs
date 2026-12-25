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

/// Whether the point `p` lies in the material: a small triangle round it is cut.
fn holds(jaw: &Solid, p: V) -> bool {
    let corner = |x: f64, y: f64| add(p, [x, y, 0.0]);
    let small = [corner(0.05, 0.0), corner(-0.05, 0.05), corner(-0.05, -0.05)];
    jaw.cut_by(small).is_some()
}

fn cube() -> Solid {
    Solid::blank([0.0; 3], [10.0; 3])
}

#[test]
fn a_solid_holds_its_material_and_not_its_cuts() {
    let jaw = cube()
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
    assert!(holds(&jaw, [1.0, 1.0, 1.0]), "inside the blank");
    assert!(!holds(&jaw, [-0.1, 1.0, 1.0]), "beside the blank");
    assert!(!holds(&jaw, [1.0, 1.0, 0.0]), "on the blank's face");
    assert!(!holds(&jaw, [5.0, 1.0, 5.0]), "in the step cut");
    assert!(!holds(&jaw, [5.0, 2.0, 8.0]), "in the relief groove");
    assert!(holds(&jaw, [5.0, 2.0, 6.5]), "between the two cuts");
    assert!(!holds(&jaw, [5.0, 1.0, 4.0]), "on the face of the step");
}

#[test]
fn a_v_groove_opens_towards_the_fixed_jaw_along_its_axis() {
    // A standing bar's groove runs along z, a lying bar's along x; both open along +y.
    for (axis, side) in [([0.0, 0.0, 1.0], 0), ([1.0, 0.0, 0.0], 2)] {
        let jaw = cube().cut(Cut::Wedge {
            apex: [5.0; 3],
            axis,
            half: std::f64::consts::FRAC_PI_4,
        });
        let at = |along: f64, across: f64| {
            let mut p = [5.0, 5.0 + along, 5.0];
            p[side] += across;
            p
        };
        assert!(!holds(&jaw, at(3.0, 0.0)), "in the middle of the groove");
        assert!(!holds(&jaw, at(3.0, 2.5)) && !holds(&jaw, at(3.0, -2.5)));
        assert!(holds(&jaw, at(3.0, 3.5)) && holds(&jaw, at(3.0, -3.5)));
        assert!(holds(&jaw, at(-1.0, 0.0)), "behind the apex");
        // Far along the groove it is still open.
        let mut end = at(3.0, 0.0);
        end[2 - side] = 1.0;
        assert!(!holds(&jaw, end), "along the groove");
    }
}

/// A flange that passes right through a jaw, with its corners and its edges' ends outside.
#[test]
fn a_triangle_with_all_its_corners_outside_is_found() {
    let through = [[-50.0, -50.0, 5.0], [50.0, -50.0, 5.0], [0.0, 90.0, 5.0]];
    let deep = cube().cut_by(through).expect("cut");
    assert!((deep - 5.0).abs() < 1e-9, "{deep}");
    // The same in the plane of the top, and past a corner of the cube.
    assert!(cube().cut_by(through.map(|p| [p[0], p[1], 10.0])).is_none());
    let past = [[8.0, 14.0, 5.0], [14.0, 8.0, 5.0], [14.0, 14.0, 5.0]];
    assert!(cube().cut_by(past).is_none());
}

#[test]
fn a_touch_is_no_cut_and_the_depth_is_from_the_nearest_side() {
    let at = |x: f64| [[x, 2.0, 2.0], [x, 8.0, 2.0], [x, 5.0, 8.0]];
    assert!(cube().cut_by(at(0.0)).is_none(), "on the side");
    assert!(cube().cut_by(at(0.001)).is_none(), "a micron in");
    let deep = cube().cut_by(at(1.0)).expect("cut");
    assert!((deep - 1.0).abs() < 1e-9, "{deep}");
}
