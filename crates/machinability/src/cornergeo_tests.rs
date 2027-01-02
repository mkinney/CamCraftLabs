//! Unit tests of cornergeo.rs (CamCraftLabs#1635), against a second way to the same numbers: the
//! round is moved until it touches both walls, and the area is counted in small squares.

use super::*;

fn walls(turn: f64, bends: [f64; 2]) -> [Wall; 2] {
    let (s, c) = turn.to_radians().sin_cos();
    let wall = |normal: V, bend: f64| Wall { normal, bend };
    [wall([1.0, 0.0, 0.0], bends[0]), wall([c, s, 0.0], bends[1])]
}

/// How far the point `p` lies in front of the wall `w`, which goes through the origin.
fn off(w: &Wall, p: [f64; 2]) -> f64 {
    if w.bend == 0.0 {
        return p[0] * w.normal[0] + p[1] * w.normal[1];
    }
    let k = 1.0 / w.bend;
    let from = (p[0] - k * w.normal[0]).hypot(p[1] - k * w.normal[1]);
    (k.abs() - from) * w.bend.signum()
}

/// The way from the wall `w` to the point `p`, a unit vector, by small steps.
fn away(w: &Wall, p: [f64; 2]) -> [f64; 2] {
    let h = 1e-6;
    let at = off(w, p);
    [
        (off(w, [p[0] + h, p[1]]) - at) / h,
        (off(w, [p[0], p[1] + h]) - at) / h,
    ]
}

/// The middle of the round of radius `r` that touches both walls, by Newton steps.
fn touching(w: &[Wall; 2], r: f64) -> [f64; 2] {
    let mut p = [0, 1].map(|k| r * (w[0].normal[k] + w[1].normal[k]));
    for _ in 0..50 {
        let (f0, f1) = (off(&w[0], p) - r, off(&w[1], p) - r);
        let (g0, g1) = (away(&w[0], p), away(&w[1], p));
        let d = g0[0] * g1[1] - g0[1] * g1[0];
        p[0] -= (f0 * g1[1] - f1 * g0[1]) / d;
        p[1] -= (f1 * g0[0] - f0 * g1[0]) / d;
    }
    p
}

const CASES: [(f64, [f64; 2]); 7] = [
    (90.0, [0.0, 0.0]),
    (60.0, [1.0 / 12.0, 0.0]),
    (60.0, [1.0 / 12.0, 1.0 / 12.0]),
    (28.0, [0.0, 1.0 / 12.0]),
    (33.0, [0.0, -0.25]),
    (90.0, [-0.25, 0.1]),
    (120.0, [-0.05, -0.05]),
];

#[test]
fn a_tool_leaves_the_distance_to_the_round_that_touches_both_walls() {
    for (turn, bends) in CASES {
        let w = walls(turn, bends);
        let p = touching(&w, 3.0);
        let want = p[0].hypot(p[1]) - 3.0;
        let got = left(&w, 3.0);
        assert!((got - want).abs() < 1e-6, "{turn} {bends:?}: {got} {want}");
    }
    // By hand: two flats at 90 degrees, 3 (sqrt 2 - 1); the window of the issue, sqrt(9 + 3.6368) - 3.
    assert!((left(&walls(90.0, [0.0; 2]), 3.0) - 1.2426).abs() < 1e-4);
    assert!((left(&walls(60.0, [1.0 / 12.0, 0.0]), 3.0) - 0.5548).abs() < 1e-4);
    // No turn leaves nothing, and a tool wider than the round wall is judged by the flats.
    assert_eq!(left(&walls(0.0, [0.0, 0.1]), 3.0), 0.0);
    let flat = left(&walls(60.0, [0.0; 2]), 3.0);
    assert!((left(&walls(60.0, [0.5, 0.0]), 3.0) - flat).abs() < 1e-9);
}

/// The area between the corner and the round about `p`: in front of both walls, outside the round,
/// nearer to the corner than the line between the two places where it touches them, and no further
/// from `p` than the corner is, which leaves out the open space behind a rib.
fn counted(w: &[Wall; 2], p: [f64; 2], r: f64) -> f64 {
    let touch = |w: &Wall| {
        let g = away(w, p);
        [p[0] - r * g[0], p[1] - r * g[1]]
    };
    let (a, b) = (touch(&w[0]), touch(&w[1]));
    let line = |q: [f64; 2]| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
    let corner = line([0.0, 0.0]);
    let (n, size) = (2400, 24.0);
    let step = size / n as f64;
    let mut count = 0;
    for i in 0..n {
        for j in 0..n {
            let q = [i, j].map(|k| (k as f64 + 0.5) * step - size / 2.0);
            let open = off(&w[0], q) > 0.0 && off(&w[1], q) > 0.0;
            let away = (q[0] - p[0]).hypot(q[1] - p[1]);
            let out = away > r && away <= p[0].hypot(p[1]);
            count += usize::from(open && out && line(q) * corner > 0.0);
        }
    }
    count as f64 * step * step
}

#[test]
fn a_fillet_adds_the_area_between_it_and_the_walls() {
    for (turn, bends) in CASES {
        let w = walls(turn, bends);
        let want = counted(&w, touching(&w, 3.0), 3.0);
        let got = fillet_area(&w, 3.0).expect("room");
        let near = (got - want).abs() < 0.01 + 0.005 * want;
        assert!(near, "{turn} {bends:?}: {got} {want}");
    }
    let flat = crate::fix::fillet_area(3.0, std::f64::consts::FRAC_PI_2);
    let got = fillet_area(&walls(90.0, [0.0; 2]), 3.0).expect("room");
    assert!((got - flat).abs() < 1e-9);
    assert!(fillet_area(&walls(60.0, [0.5, 0.0]), 3.0).is_none());
}
