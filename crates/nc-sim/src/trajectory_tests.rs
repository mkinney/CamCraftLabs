//! Hand-computed cases of the speed profile, the planner and the corner speed.

use std::f64::consts::PI;

use super::*;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn long_move_accelerates_cruises_and_stops() {
    // 100 long, 5/s top speed, 1/s²: 5 s up (12.5), 75 at 5/s (15 s), 5 s down: 25 s.
    assert!(close(seg_time(100.0, 0.0, 0.0, 5.0, 1.0), 25.0));
}

#[test]
fn short_move_never_reaches_top_speed() {
    // 10 long, 1/s²: peak √10 at the middle, t = 2·√10.
    assert!(close(
        seg_time(10.0, 0.0, 0.0, 5.0, 1.0),
        2.0 * 10f64.sqrt()
    ));
}

#[test]
fn pure_ramp_takes_v_over_a() {
    let v1 = (2.0f64 * 1.0 * 8.0).sqrt();
    assert!(close(seg_time(8.0, 0.0, v1, 100.0, 1.0), v1 / 1.0));
}

#[test]
fn zero_length_takes_no_time() {
    assert_eq!(seg_time(0.0, 0.0, 0.0, 5.0, 1.0), 0.0);
}

#[test]
fn two_straight_moves_run_as_one() {
    // Two 50-long moves with no stop between them take as long as one 100-long move.
    let s = Seg {
        len: 50.0,
        vmax: 5.0,
        accel: 1.0,
    };
    let t = plan(&[s, s], &[0.0, f64::INFINITY, 0.0]);
    assert!(close(t[0] + t[1], 25.0), "{t:?}");
}

#[test]
fn a_stop_between_two_moves_costs_a_ramp_each() {
    let s = Seg {
        len: 50.0,
        vmax: 5.0,
        accel: 1.0,
    };
    // Each: 5 s up, 25 at 5/s (5 s), 5 s down = 15 s.
    let t = plan(&[s, s], &[0.0, 0.0, 0.0]);
    assert!(close(t[0], 15.0) && close(t[1], 15.0), "{t:?}");
}

#[test]
fn the_planner_slows_down_in_time_for_a_short_last_move() {
    // A slow corner limit (1/s) after a long move: the move must end at 1/s.
    let long = Seg {
        len: 100.0,
        vmax: 5.0,
        accel: 1.0,
    };
    let t = plan(&[long, long], &[0.0, 1.0, 0.0]);
    // First: 5 s up (12.5), down from 5 to 1: 4 s over 12; cruise 75.5 at 5 (15.1 s).
    assert!(close(t[0], 5.0 + 4.0 + 75.5 / 5.0), "{t:?}");
}

#[test]
fn corner_speed_of_a_right_angle() {
    // 90°: h = 45°, r = tol·sin45/(1 − sin45) = 2.41421·tol; v = √(a·r).
    let tol = 0.001;
    let r = tol * (PI / 4.0).sin() / (1.0 - (PI / 4.0).sin());
    assert!(close(
        blend_speed(PI / 2.0, tol, 10.0, 1.0),
        (10.0 * r).sqrt()
    ));
}

#[test]
fn corner_blend_must_fit_in_the_moves() {
    // A large tolerance on short moves: the room (half the shorter move) decides.
    let room = 0.01;
    let v = blend_speed(PI / 2.0, 1.0, 10.0, room);
    assert!(close(v, (10.0 * room * (PI / 4.0).tan()).sqrt()));
}

#[test]
fn straight_on_has_no_corner_and_a_reversal_stops() {
    assert_eq!(blend_speed(0.0, 0.001, 10.0, 1.0), f64::INFINITY);
    assert_eq!(blend_speed(PI, 0.001, 10.0, 1.0), 0.0);
}

#[test]
fn quarter_arc_length_and_tangents() {
    // From (1,0) to (0,1) around the origin, counter-clockwise, XY plane.
    let g = arc([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0; 3], true, [0, 1, 2]).expect("arc");
    assert!(close(g.len, PI / 2.0));
    assert!(close(g.dir_in[1], 1.0), "{:?}", g.dir_in);
    assert!(close(g.dir_out[0], -1.0), "{:?}", g.dir_out);
    assert_eq!(g.radius, Some(1.0));
}

#[test]
fn full_circle_and_helix() {
    let g = arc([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0; 3], false, [0, 1, 2]).expect("arc");
    assert!(close(g.len, 2.0 * PI));
    let h = arc([1.0, 0.0, 0.0], [1.0, 0.0, -1.0], [0.0; 3], true, [0, 1, 2]).expect("helix");
    assert!(close(h.len, (2.0 * PI).hypot(1.0)));
    assert!(h.dir_in[2] < 0.0);
}

#[test]
fn line_shares_and_turn_angle() {
    let g = line([0.0; 3], [3.0, 4.0, 0.0]);
    assert!(close(g.len, 5.0));
    assert!(close(g.share[0], 0.6) && close(g.share[1], 0.8));
    assert!(close(
        turn_angle([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        PI / 2.0
    ));
}

#[test]
fn collinear_moves_off_an_axis_are_straight() {
    // Directions built from decimal coordinates, as the planner builds them (CamCraftLabs#213
    // review): acos of their dot product gave about 1.5e-8 rad, above STRAIGHT.
    let pairs = [
        ([0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 2.0, 0.0]),
        ([0.0, 0.0, 0.0], [0.1, 0.3, 0.0], [0.2, 0.6, 0.0]),
        ([0.1, 0.3, 0.0], [0.2, 0.6, 0.0], [0.3, 0.9, 0.0]),
        ([0.0, 0.0, 0.0], [0.1, 0.2, -0.3], [0.3, 0.6, -0.9]),
    ];
    for (p, q, r) in pairs {
        let t = turn_angle(line(p, q).dir_out, line(q, r).dir_in);
        assert!(t < STRAIGHT, "{p:?} {q:?} {r:?}: {t:e} rad");
    }
    // A real turn of 1e-6 rad stays a corner.
    let tiny = turn_angle([1.0, 0.0, 0.0], [1e-6f64.cos(), 1e-6f64.sin(), 0.0]);
    assert!((tiny - 1e-6).abs() < 1e-12, "{tiny:e}");
}
