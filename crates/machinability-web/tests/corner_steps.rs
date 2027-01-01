//! A sharp corner that is drawn in small flats keeps its finding, and a right round in flats has
//! none (review of CamCraftLabs#1635).
//! Provenance: our own parts; what the tool leaves is measured by `outline::steps::left_at`.

mod outline;
#[allow(dead_code)] // the other shapes of the writer
mod stepgen;

use machinability::analysis::Mark;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step::read_within;
use outline::steps::{Flats, chords, curve, left_at, on_round, stepped, turn_at};
use outline::{Pt, Q, arc, lines, plate, rect};

fn rated(opening: &[Pt], r: f64, floor: f64) -> Analysis {
    let step = plate(&rect(110.0, 80.0), &[(opening.to_vec(), floor)], 12.0);
    let s = Settings {
        tool_min_radius: r,
        ..Settings::default()
    };
    let b = read_within(&step, 0.05).expect("the part reads");
    analyze("part.step", &b, &s).expect("analysis")
}

/// Which corners of the opening have a finding.
fn found(a: &Analysis, opening: &[Pt]) -> Vec<bool> {
    let at = |q: &Pt| {
        a.marks.iter().any(|m: &Mark| {
            m.rule_id == "MACH-SHARP-CORNER" && (m.at[0] - q.p[0]).hypot(m.at[1] - q.p[1]) < 1e-3
        })
    };
    opening.iter().map(at).collect()
}

/// Every bend of more than 1.2 degrees where the tool leaves 0.1 mm has a finding (the rule takes a
/// smaller one for a smooth wall), as a pocket and as a window, and in the
/// worst one it leaves at least `least`.
fn sharp(name: &str, opening: &[Pt], r: f64, least: f64) {
    let at = |k: usize| left_at(opening, k, r, 20.0);
    let left: Vec<f64> = (0..opening.len()).map(at).collect();
    let most = left.iter().copied().fold(0.0, f64::max);
    assert!(most >= least, "{name}: the tool leaves {most}");
    for floor in [0.0, 4.0] {
        let a = rated(opening, r, floor);
        for (k, has) in found(&a, opening).iter().enumerate() {
            let slight = left[k] < 0.1 || turn_at(opening, k) < 1.2;
            assert!(*has || slight, "{name}, bend {k}: {}", left[k]);
        }
        // The corner stops the part, also where EDM can make it: at most 69 then (CamCraftLabs#1644).
        assert!(a.outlook.is_some(), "{name}: {}", a.verdict);
        assert!(a.score <= 69.0, "{name}: {}", a.score);
    }
}

fn quiet(name: &str, opening: &[Pt], r: f64) {
    for floor in [0.0, 4.0] {
        let a = rated(opening, r, floor);
        assert!(!found(&a, opening).contains(&true), "{name}");
    }
}

/// A clockwise opening with two corners of `inside` degrees and two of 180 less that.
fn slanted(x: f64, y: f64, inside: f64) -> Vec<Q> {
    let over = y / inside.to_radians().tan() / 2.0;
    let (x, y) = (x / 2.0, y / 2.0);
    vec![
        [-x + over, y],
        [x + over, y],
        [x - over, -y],
        [-x - over, -y],
    ]
}

fn square(x: f64, y: f64) -> Vec<Q> {
    slanted(x, y, 90.0)
}

/// The four pockets of the review, with what it worked out by hand.
#[test]
fn the_pockets_of_the_review_keep_their_corners() {
    let one = Flats {
        turns: vec![45.0; 2],
        lengths: vec![0.04],
    };
    let cases: [(&str, Flats, f64, f64); 4] = [
        ("one flat of 0.04", one, 1.0, 0.38),
        ("R0.05", on_round(90.0, 3, 0.05), 3.0, 1.21),
        ("R1", on_round(90.0, 3, 1.0), 3.0, 0.82),
        ("R2.5", on_round(90.0, 7, 2.5), 3.0, 0.2),
    ];
    for (name, flats, r, least) in cases {
        let opening = stepped(&square(50.0, 30.0), &|_, _| flats.clone());
        sharp(name, &opening, r, least);
    }
}

/// Corners of 60, 90 and 120 degrees in 2, 3, 5 and 20 flats, all alike and not.
#[test]
fn a_corner_in_small_flats_keeps_its_finding() {
    for inside in [60.0, 90.0] {
        for n in [2, 3, 5, 20] {
            for size in [0.05, 1.0] {
                let shares: Vec<f64> = (0..n).map(|i| 1.0 + (i % 3) as f64).collect();
                let corners = slanted(45.0, 30.0, inside);
                let name = format!("{inside} degrees, {n} flats, R{size}");
                let even = stepped(&corners, &|_, t| on_round(t, n, size));
                sharp(&name, &even, 3.0, 0.3);
                let uneven = stepped(&corners, &|_, t| chords(t, &shares, size));
                sharp(&format!("{name}, uneven"), &uneven, 3.0, 0.3);
            }
        }
    }
}

/// The square ends of a slot 8 mm wide.
#[test]
fn a_slot_keeps_the_corners_of_its_ends() {
    for n in [2, 3, 5, 20] {
        let opening = stepped(&square(50.0, 8.0), &|_, t| on_round(t, n, 0.5));
        sharp(&format!("slot, {n} flats"), &opening, 3.0, 0.9);
    }
}

/// A flat closes a round window of R12; the two corners between them are drawn in `n` flats that
/// start `size` mm from the corner on both walls.
fn beside_round(n: usize, even: bool, size: f64) -> Vec<Pt> {
    let r = 12.0;
    let on = |a: f64| [r * a.cos(), r * a.sin()];
    let turn = 60_f64.to_radians();
    let c = on(turn);
    let upper = curve(on(turn + size / r), c, [c[0], c[1] - size], n, even);
    let mut all = upper.clone();
    all.extend(upper.iter().rev().map(|q| [q[0], -q[1]]));
    let mut out = lines(&all);
    if let Some(last) = out.last_mut() {
        *last = arc(last.p[0], last.p[1], [0.0; 2], false);
    }
    out
}

#[test]
fn a_corner_in_small_flats_beside_a_round_wall_keeps_its_finding() {
    for n in [2, 3, 5, 20] {
        for even in [true, false] {
            let name = format!("round, {n} flats, even {even}");
            sharp(&name, &beside_round(n, even, 0.4), 3.0, 0.4);
        }
    }
}

/// Rounds that the tool fits into, drawn in chords and in flats that touch them.
#[test]
fn a_right_round_in_flats_is_quiet() {
    for inside in [60.0, 90.0] {
        for n in [5, 8, 20] {
            for r in [3.0, 3.5, 6.0] {
                let corners = slanted(50.0, 40.0, inside);
                let name = format!("{inside} degrees, {n} flats, R{r}");
                quiet(&name, &stepped(&corners, &|_, t| on_round(t, n, r)), 3.0);
                let shares: Vec<f64> = (0..n).map(|i| 1.0 + 0.2 * (i % 2) as f64).collect();
                let cut = stepped(&corners, &|_, t| chords(t, &shares, r));
                quiet(&format!("{name}, chords"), &cut, 3.0);
            }
        }
    }
    // The round ends of a slot as wide as the tool, and of one a little wider.
    for (width, n) in [(6.0, 9), (6.0, 20), (6.4, 12)] {
        let r = width / 2.0 - 1e-4;
        let opening = stepped(&square(50.0, width), &|_, t| chords(t, &vec![1.0; n], r));
        quiet(&format!("slot {width}, {n} chords"), &opening, 3.0);
    }
}

/// The tool touches the flat between two bends of 25 degrees from 3 (tan 12.5 + tan 12.5) = 1.33 mm
/// on. Alone each of them leaves 0.073 mm.
#[test]
fn a_flat_that_the_tool_touches_parts_two_slight_bends() {
    let bends = |l: f64| {
        let (x, y) = (l / 2.0, 15.0 + 10.0 * 25_f64.to_radians().tan());
        let far = x + 10.0;
        let opening = lines(&[
            [-far, 15.0],
            [-x, y],
            [x, y],
            [far, 15.0],
            [far, -15.0],
            [-far, -15.0],
        ]);
        let has = found(&rated(&opening, 3.0, 4.0), &opening);
        ([has[1], has[2]], left_at(&opening, 1, 3.0, 20.0))
    };
    for (l, want) in [(1.4, false), (1.25, false), (0.7, true)] {
        let (has, left) = bends(l);
        assert_eq!(left >= 0.1, want, "{l}: {left}");
        assert_eq!(has, [want; 2], "{l}: {left}");
    }
}

/// With an R0.2 tool a square corner leaves less than 0.1 mm and counts all the same, whole or with
/// a tiny flat; a round of R0.18 in flats does not.
#[test]
fn a_square_corner_with_a_tiny_flat_stays_with_a_very_small_tool() {
    let q = square(40.0, 30.0);
    let tiny = stepped(&q, &|_, t| on_round(t, 1, 0.02));
    assert!(!found(&rated(&tiny, 0.2, 4.0), &tiny).contains(&false));
    let round = stepped(&q, &|_, t| on_round(t, 5, 0.18));
    quiet("R0.18", &round, 0.2);
}
