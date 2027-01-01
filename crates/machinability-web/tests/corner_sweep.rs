//! Made-up corners in small flats, over 500 of them, against what the tool leaves in each bend as
//! `outline::steps::left_at` measures it, which shares no code with the rule (review of
//! CamCraftLabs#1635). `--nocapture` prints one line for each bend, to compare two versions.
//! Provenance: our own parts, from a fixed row of numbers.

mod outline;
#[allow(dead_code)] // the other shapes of the writer
mod stepgen;

use machinability::{Settings, analyze};
use machinability_web::step::read_within;
use outline::steps::{Flats, chords, curve, left_at, on_round, stepped, turn_at};
use outline::{Pt, Q, arc, lines, plate, rect};

/// The limit of the rule, and how near to it a bend is not judged, in mm.
const LIMIT: f64 = 0.1;
const NEAR: f64 = 0.002;

/// A row of numbers that look random and are always the same.
struct Row(u64);

impl Row {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 40) as f64 / (1u64 << 24) as f64
    }

    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }

    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[((self.next() * all.len() as f64) as usize).min(all.len() - 1)]
    }
}

/// One corner in 1 to 20 flats: alike, as chords of uneven length, or any that turn as far.
fn flats(row: &mut Row, turn: f64, size: f64) -> Flats {
    let n = row.of(&[1, 1, 2, 2, 3, 3, 4, 5, 7, 12, 20]);
    match row.of(&[0, 1, 2]) {
        0 => on_round(turn, n, size),
        1 => {
            let shares: Vec<f64> = (0..n).map(|_| row.within(0.5, 1.5)).collect();
            chords(turn, &shares, size)
        }
        _ => {
            let parts: Vec<f64> = (0..=n).map(|_| row.within(0.3, 1.0)).collect();
            let sum: f64 = parts.iter().sum();
            Flats {
                turns: parts.iter().map(|p| turn * p / sum).collect(),
                lengths: (0..n)
                    .map(|_| size * row.within(0.2, 1.8) / n as f64)
                    .collect(),
            }
        }
    }
}

/// A clockwise pocket with two corners of `inside` degrees, or a slot.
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

/// A round window that a flat closes, with both corners in flats.
fn beside_round(row: &mut Row, r: f64, size: f64) -> Vec<Pt> {
    let on = |a: f64| [r * a.cos(), r * a.sin()];
    let turn = row.within(35.0, 110.0).to_radians();
    let c = on(turn);
    let n = row.of(&[1, 2, 3, 5, 20]);
    let even = row.of(&[true, false]);
    let upper = curve(on(turn + size / r), c, [c[0], c[1] - size], n, even);
    let mut all = upper.clone();
    all.extend(upper.iter().rev().map(|q| [q[0], -q[1]]));
    let mut out = lines(&all);
    if let Some(last) = out.last_mut() {
        *last = arc(last.p[0], last.p[1], [0.0; 2], false);
    }
    out
}

/// The opening number `i` of the kind `kind`, its number of corners and the radius of the tool.
fn opening(kind: usize, i: usize) -> (Vec<Pt>, usize, f64) {
    let mut row = Row((kind * 1000 + i) as u64 + 7);
    for _ in 0..4 {
        row.next();
    }
    let r = row.of(&[0.5, 1.0, 1.5, 2.0, 3.0, 3.0, 4.0]);
    match kind {
        // Pockets whose flats are small, or nearly as large as the tool.
        0 | 1 => {
            let inside = row.of(&[45.0, 60.0, 75.0, 90.0, 90.0, 90.0]);
            let size = if kind == 0 {
                r * row.within(0.01, 0.3)
            } else {
                r * row.within(0.3, 0.97)
            };
            let q = slanted(52.0, 36.0, inside);
            let made: Vec<Flats> = (0..4)
                .map(|k| flats(&mut row, turn_at(&lines(&q), k), size))
                .collect();
            (stepped(&q, &|k, _| made[k].clone()), 4, r)
        }
        // Right rounds: the tool fits into each.
        2 => {
            let q = slanted(56.0, 44.0, row.of(&[60.0, 75.0, 90.0]));
            let (n, size) = (row.of(&[4, 6, 9, 15, 25]), r * row.within(1.0, 2.0));
            let touching = row.of(&[true, false]);
            let of = |_: usize, t: f64| {
                if touching {
                    on_round(t, n, size)
                } else {
                    chords(t, &vec![1.0; n], size)
                }
            };
            (stepped(&q, &of), 4, r)
        }
        // Slots a little wider than the tool.
        3 => {
            let wide = 2.0 * r * row.within(1.05, 1.6);
            let q = slanted(50.0, wide, 90.0);
            let size = r * row.within(0.02, 0.9);
            let made: Vec<Flats> = (0..4).map(|_| flats(&mut row, 90.0, size)).collect();
            (stepped(&q, &|k, _| made[k].clone()), 4, r)
        }
        // Beside a round wall.
        _ => {
            let size = r * row.within(0.02, 0.8);
            let wall = row.within(14.0, 22.0);
            (beside_round(&mut row, wall, size), 2, r)
        }
    }
}

/// Rates the openings `from..to` of a kind and gives the number of its corners.
fn sweep(kind: usize, range: std::ops::Range<usize>) -> usize {
    let (mut corners, mut wrong) = (0, Vec::new());
    for i in range {
        let (all, n, r) = opening(kind, i);
        corners += n;
        let floor = if i % 2 == 0 { 4.0 } else { 0.0 };
        let step = plate(&rect(110.0, 80.0), &[(all.clone(), floor)], 12.0);
        let s = Settings {
            tool_min_radius: r,
            ..Settings::default()
        };
        let b = read_within(&step, 0.05).expect("the part reads");
        let a = analyze("part.step", &b, &s).expect("analysis");
        for (k, q) in all.iter().enumerate() {
            let has = a.marks.iter().any(|m| {
                m.rule_id == "MACH-SHARP-CORNER"
                    && (m.at[0] - q.p[0]).hypot(m.at[1] - q.p[1]) < 1e-4
            });
            let left = left_at(&all, k, r, 10.0 * r);
            println!(
                "BEND {kind} {i} {k} r={r} x={:.4} y={:.4} left={left:.4} has={}",
                q.p[0],
                q.p[1],
                u8::from(has)
            );
            // Below the limit only a corner that turns far counts, where the tool leaves at least
            // half of what it leaves in a bend of 50 degrees with no flats.
            let least = 0.5 * r * (1.0 / 25_f64.to_radians().cos() - 1.0);
            // The rule takes a bend of less than 1.15 degrees for a smooth wall.
            let smooth = turn_at(&all, k) < 1.2;
            if !has && !smooth && left > LIMIT + NEAR || has && left < (LIMIT - NEAR).min(least) {
                wrong.push(format!("kind {kind}, part {i}, bend {k}: {left:.4} {has}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} bends: {wrong:#?}", wrong.len());
    corners
}

/// One test for each kind and part of it, so that they run side by side.
macro_rules! sweeps {
    ($($name:ident: $kind:expr, $range:expr, $corners:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(sweep($kind, $range), $corners);
        })*
    };
}

sweeps! {
    tiny_flats_a: 0, 0..20, 80;
    tiny_flats_b: 0, 20..40, 80;
    longer_flats_a: 1, 0..20, 80;
    longer_flats_b: 1, 20..40, 80;
    right_rounds: 2, 0..25, 100;
    slots_a: 3, 0..15, 60;
    slots_b: 3, 15..30, 60;
    beside_round_walls: 4, 0..40, 80;
}
