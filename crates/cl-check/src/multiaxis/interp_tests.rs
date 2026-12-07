use super::*;
use crate::index::angle_between;
use crate::multiaxis::kin::tests::HEAD_HEAD;

const LIM: Limits = Limits {
    tolerance: 0.01,
    max_step: 1.0,
    reach: 100.0,
};

fn st(x: f64, a: f64, b: f64) -> State {
    State {
        xyz: [x, 0.0, 0.0],
        angles: vec![a, b],
    }
}

#[test]
fn steps_follow_the_longer_of_distance_and_turn() {
    // 10 mm at 1 mm: 10 steps; no turn.
    assert_eq!(steps(&st(0.0, 0.0, 0.0), &st(10.0, 0.0, 0.0), &LIM), 10);
    // No travel, 90 degrees: t <= sqrt(8*0.01/100) = 0.02828 rad = 1.62 deg: 56 steps.
    assert_eq!(steps(&st(0.0, 0.0, 0.0), &st(0.0, 0.0, 90.0), &LIM), 56);
    // The largest turn of any axis counts, not the sum.
    assert_eq!(steps(&st(0.0, 0.0, 0.0), &st(0.0, 90.0, 90.0), &LIM), 56);
    // A move that goes nowhere is one step.
    assert_eq!(steps(&st(1.0, 0.0, 0.0), &st(1.0, 0.0, 0.0), &LIM), 1);
}

#[test]
fn a_tighter_tolerance_or_a_longer_tool_gives_more_steps() {
    let (a, b) = (st(0.0, 0.0, 0.0), st(0.0, 0.0, 90.0));
    let tight = Limits {
        tolerance: 0.001,
        ..LIM
    };
    let long = Limits {
        reach: 200.0,
        ..LIM
    };
    assert!(steps(&a, &b, &tight) > steps(&a, &b, &LIM));
    assert!(steps(&a, &b, &long) > steps(&a, &b, &LIM));
}

#[test]
fn the_chord_error_of_the_far_end_stays_within_the_tolerance() {
    let k = Kinematics::from_mch(HEAD_HEAD).expect("machine");
    let w = Waypoint {
        line: 3,
        op: String::new(),
        rapid: false,
        to: st(0.0, 0.0, 90.0),
        from: Some(st(0.0, 0.0, 0.0)),
    };
    let s = samples(&w, &k, &LIM);
    assert_eq!(s.len(), 56);
    // Between two samples the true axis (the angle at the half step) is off
    // the chord of the two sample axes by far less than the tolerance at the
    // far end of the tool.
    let half = |i: usize| {
        let t = (i as f64 + 0.5) / 56.0;
        k.pose([0.0; 3], &[0.0, 90.0 * t]).axis
    };
    let mut worst = 0.0f64;
    for i in 1..s.len() {
        let (p, q, m) = (s[i - 1].pose.axis, s[i].pose.axis, half(i));
        let mid = [0, 1, 2].map(|c| (p[c] + q[c]) / 2.0);
        let err = (0..3).map(|c| (m[c] - mid[c]).powi(2)).sum::<f64>().sqrt() * LIM.reach;
        worst = worst.max(err);
    }
    assert!(worst <= LIM.tolerance, "worst far-end error {worst}");
    // The last sample is the end pose.
    assert!(angle_between(s[55].pose.axis, k.tool_axis(&[0.0, 90.0])) < 1e-9);
}

#[test]
fn a_move_with_an_unknown_start_is_checked_at_its_end_only() {
    let k = Kinematics::from_mch(HEAD_HEAD).expect("machine");
    let w = Waypoint {
        line: 9,
        op: String::new(),
        rapid: true,
        to: st(5.0, 0.0, 0.0),
        from: None,
    };
    let s = samples(&w, &k, &LIM);
    assert_eq!(s.len(), 1);
    assert_eq!(
        (s[0].line, s[0].rapid, s[0].pose.tip),
        (9, true, [5.0, 0.0, 0.0])
    );
}

#[test]
fn rotary_angles_interpolate_linearly_not_along_a_great_circle() {
    // A 0 -> 90 with B 0 -> 90: the axis at the half step is that of A45 B45.
    let k = Kinematics::from_mch(HEAD_HEAD).expect("machine");
    let w = Waypoint {
        line: 1,
        op: String::new(),
        rapid: false,
        to: st(0.0, 90.0, 90.0),
        from: Some(st(0.0, 0.0, 0.0)),
    };
    let s = samples(&w, &k, &LIM);
    let n = s.len();
    assert_eq!(n % 2, 0);
    let mid = s[n / 2 - 1].pose.axis;
    assert!(angle_between(mid, k.tool_axis(&[45.0, 45.0])) < 1e-9);
}
