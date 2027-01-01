//! Tests of outline.rs on legs made of small squares (CamCraftLabs#1629). Our own shapes.

use super::{End, Flat, Outline, share_a_disc};

/// A leg of `n` squares of 1 mm each way from `from`, without those that `open` names, turned about
/// the origin by `turn`.
fn leg(from: Flat, n: [usize; 2], turn: f64, open: impl Fn(usize, usize) -> bool) -> Outline {
    let (s, c) = turn.sin_cos();
    let at = |i: usize, j: usize| {
        let (x, y) = (from[0] + i as f64, from[1] + j as f64);
        [c * x - s * y, s * x + c * y]
    };
    let squares = (0..n[0]).flat_map(|i| (0..n[1]).map(move |j| (i, j)));
    let two = |(i, j): (usize, usize)| {
        let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
        [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    };
    let all: Vec<_> = squares
        .filter(|(i, j)| !open(*i, *j))
        .flat_map(two)
        .collect();
    Outline::new(&all, Vec::new())
}

fn full(from: Flat, n: [usize; 2]) -> Outline {
    leg(from, n, 0.0, |_, _| false)
}

/// Holes of 4 x 4 mm with webs of 2 mm between them, where no disc of 2 mm fits.
fn sieve(i: usize, j: usize) -> bool {
    i % 6 > 1 && j % 6 > 1
}

#[test]
fn the_shared_part_is_measured_and_not_the_legs() {
    for long in [20, 400] {
        let a = full([0.0, 0.0], [long, 20]);
        for (deep, shared) in [
            (-1.0, false),
            (3.0, false),
            (4.0, false),
            (4.4, true),
            (9.0, true),
        ] {
            let b = full([0.0, 20.0 - deep], [long, 20]);
            assert_eq!(share_a_disc(&a, &b, 2.0), shared, "{long} {deep}");
            assert_eq!(share_a_disc(&b, &a, 2.0), shared, "{long} {deep}");
        }
    }
}

#[test]
fn a_leg_on_a_leg_with_holes_is_found() {
    let holes = leg([0.0, 0.0], [62, 62], 0.0, sieve);
    assert!(share_a_disc(&holes, &full([-5.0, -5.0], [80, 80]), 2.0));
    assert!(share_a_disc(&holes, &full([20.0, 20.0], [80, 80]), 2.0));
    let same = leg([0.0, 0.0], [62, 62], 0.0, sieve);
    assert!(share_a_disc(&holes, &same, 2.0));
}

#[test]
fn a_tab_in_its_window_lies_on_nothing() {
    let window = |i: usize, j: usize| (10..30).contains(&i) && (10..30).contains(&j);
    let plate = leg([0.0, 0.0], [40, 40], 0.0, window);
    assert!(!share_a_disc(&plate, &full([11.0, 11.0], [18, 18]), 2.0));
    assert!(!share_a_disc(&plate, &full([10.0, 10.0], [20, 20]), 2.0));
    // A tab with holes of its own.
    let tab = leg([11.0, 11.0], [18, 18], 0.0, |i, j| i % 6 == 3 && j % 6 == 3);
    assert!(!share_a_disc(&plate, &tab, 2.0));
    assert!(share_a_disc(&plate, &full([16.0, 11.0], [19, 18]), 2.0));
}

#[test]
fn legs_beside_each_other_share_nothing_at_any_angle() {
    for turn in [0.0, 0.3, 0.8, 2.0] {
        let a = leg([0.0, 0.0], [302, 32], turn, sieve);
        let b = leg([0.0, 33.0], [302, 32], turn, sieve);
        assert!(!share_a_disc(&a, &b, 2.0), "{turn}");
    }
}

#[test]
fn the_end_at_a_bend_does_not_count_but_what_lies_past_it_does() {
    // Both legs run 4 mm past the middle of the bend, the line at 16 mm.
    let pair = |deep: f64| {
        let end = |at: f64| End {
            at: [10.0, at],
            along: [1.0, 0.0],
            long: 10.0 + 2.0 * deep,
            deep,
        };
        let mut a = full([0.0, 0.0], [20, 20]);
        let mut b = full([0.0, 12.0], [20, 20]);
        a.ends.push(end(20.0));
        b.ends.push(end(12.0));
        (a, b)
    };
    let (a, b) = pair(4.0);
    assert!(!share_a_disc(&a, &b, 1.0));
    // A leg that lies on both of them is still seen.
    let third = full([5.0, 10.0], [10, 12]);
    assert!(share_a_disc(&a, &third, 1.0) && share_a_disc(&b, &third, 1.0));
    let (a, b) = pair(0.5);
    assert!(share_a_disc(&a, &b, 1.0));
}
