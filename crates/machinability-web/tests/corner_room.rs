//! Sharp corners in small flats that also bend to the outside, whose points are rounded, or that end
//! a steep tip, against what the tool leaves in each bend as `outline::steps::left_at` measures it,
//! which shares no code with the rule (review of CamCraftLabs#1635). Right rounds stay quiet.
//! `--nocapture` prints one line for each bend, to compare two versions.
//! Provenance: our own parts.

mod outline;
#[allow(dead_code)] // the other shapes of the writer
mod stepgen;

use machinability::{Settings, analyze};
use machinability_web::step::read_within;
use outline::steps::{Flats, chords, left_at, on_round, stepped, turn_at};
use outline::{Pt, Q, arc, line, lines, plate, rect};

/// The limit of the rule, and how near to it a bend is not judged, in mm.
const LIMIT: f64 = 0.1;
const NEAR: f64 = 0.002;

/// Rates the opening as a pocket (`floor` over 0) or a window: what the tool leaves in each bend, and
/// whether the bend has a finding.
fn rated(name: &str, all: &[Pt], r: f64, floor: f64) -> Vec<(f64, bool)> {
    let step = plate(&rect(130.0, 90.0), &[(all.to_vec(), floor)], 12.0);
    let s = Settings {
        tool_min_radius: r,
        ..Settings::default()
    };
    let b = read_within(&step, 0.05).expect("the part reads");
    let a = analyze("part.step", &b, &s).expect("analysis");
    let bend = |(k, q): (usize, &Pt)| {
        let has = a.marks.iter().any(|m| {
            m.rule_id == "MACH-SHARP-CORNER" && (m.at[0] - q.p[0]).hypot(m.at[1] - q.p[1]) < 1e-4
        });
        let left = left_at(all, k, r, 10.0 * r);
        let turn = turn_at(all, k);
        println!(
            "BEND {name} {k} r={r} turn={turn:.3} left={left:.4} has={}",
            u8::from(has)
        );
        (left, has)
    };
    all.iter().enumerate().map(bend).collect()
}

/// True when the outline bends to the outside at `k`: the opening runs clockwise.
fn outside(all: &[Pt], k: usize) -> bool {
    let n = all.len();
    let (a, b, c) = (all[(k + n - 1) % n].p, all[k].p, all[(k + 1) % n].p);
    (b[0] - a[0]) * (c[1] - b[1]) > (b[1] - a[1]) * (c[0] - b[0])
}

/// Every inside bend where the tool leaves the limit has a finding, and the worst one leaves at least
/// `least`. The rule takes a bend of less than 1.15 degrees for a smooth wall.
fn sharp(name: &str, all: &[Pt], r: f64, least: f64) {
    for floor in [4.0, 0.0] {
        let bends = rated(name, all, r, floor);
        let most = bends.iter().map(|b| b.0).fold(0.0, f64::max);
        assert!(most >= least, "{name}: the tool leaves {most}");
        assert!(
            most < LIMIT + NEAR || bends.iter().any(|b| b.1),
            "{name}: no finding"
        );
        for (k, (left, has)) in bends.iter().enumerate() {
            let judged = !outside(all, k) && turn_at(all, k) > 1.2;
            assert!(
                *has || !judged || *left < LIMIT + NEAR,
                "{name}, bend {k}: {left}"
            );
        }
    }
}

fn quiet(name: &str, all: &[Pt], r: f64) {
    let bends = rated(name, all, r, 4.0);
    assert!(bends.iter().all(|b| !b.1), "{name}: {bends:?}");
}

fn square() -> Vec<Q> {
    vec![[-25.0, 15.0], [25.0, 15.0], [25.0, -15.0], [-25.0, -15.0]]
}

/// A clockwise wedge with one tip of `inside` degrees at the left and two wide corners.
fn wedge(inside: f64) -> Vec<Q> {
    let half = 50.0 * (inside / 2.0).to_radians().tan();
    vec![[-50.0, 0.0], [0.0, half], [0.0, -half]]
}

/// The same with a wide end, for a tip that is too steep to have room for the tool.
fn tip(inside: f64, of: &dyn Fn(f64) -> Flats) -> Vec<Pt> {
    let none = |t: f64| Flats {
        turns: vec![t],
        lengths: vec![],
    };
    stepped(&wedge(inside), &|k, t| if k == 0 { of(t) } else { none(t) })
}

/// The outline with its points on a grid.
fn on_grid(all: &[Pt], grid: f64) -> Vec<Pt> {
    let mut out: Vec<Pt> = Vec::new();
    for q in all {
        let p = q.p.map(|x| (x / grid).round() * grid);
        if out.last().is_none_or(|l| l.p != p) {
            out.push(line(p[0], p[1]));
        }
    }
    if out.len() > 1 && out[0].p == out[out.len() - 1].p {
        out.pop();
    }
    out
}

/// Five bends in each corner of a square pocket, the middle one to the outside; then two of seven.
fn outside_bends(deg: f64) {
    for r in [1.0, 3.0] {
        for flat in [0.03, 0.1, 0.3] {
            for places in [vec![2], vec![1, 5], vec![2, 4]] {
                let n = if places.len() == 1 { 5 } else { 7 };
                let bends = places.len() as f64;
                let inner = (90.0 + bends * deg) / (n as f64 - bends);
                let turns = (0..n)
                    .map(|k| if places.contains(&k) { -deg } else { inner })
                    .collect();
                let flats = Flats {
                    turns,
                    lengths: vec![flat; n - 1],
                };
                let all = stepped(&square(), &|_, _| flats.clone());
                let name = format!("outside-{deg}-{flat}-{places:?}").replace(' ', "");
                // The R1 tool gets between flats of 0.3 mm.
                let least = if r < 2.0 && flat > 0.2 { 0.0 } else { 0.1 };
                sharp(&name, &all, r, least);
            }
        }
    }
}

#[test]
fn outside_bends_of_less_than_a_degree_hold_no_tool() {
    for deg in [0.04, 0.1, 0.5] {
        outside_bends(deg);
    }
}

#[test]
fn outside_bends_of_a_few_degrees_hold_no_tool() {
    for deg in [1.0, 2.0, 5.0] {
        outside_bends(deg);
    }
}

#[test]
fn outside_bends_of_ten_and_twenty_degrees_hold_no_tool() {
    for deg in [10.0, 20.0] {
        outside_bends(deg);
    }
}

/// The corner of the first reviewer: five bends of 22 degrees and four of 5 to the outside.
#[test]
fn bends_in_and_out_by_turns_are_one_corner() {
    let flats = Flats {
        turns: vec![22.0, -5.0, 22.0, -5.0, 22.0, -5.0, 22.0, -5.0, 22.0],
        lengths: vec![0.04; 8],
    };
    let all = stepped(&square(), &|_, _| flats.clone());
    sharp("by-turns", &all, 3.0, 1.1);
}

/// A long step to the outside does hold the tool: the bends on both sides of it stay slight.
#[test]
fn an_outside_bend_that_holds_the_tool_parts_two_bends() {
    let mut all = square();
    let up = 10.0 * 20_f64.to_radians().tan();
    all.splice(
        1..1,
        [
            [-14.0, 15.0],
            [-4.0, 15.0 - up],
            [4.0, 15.0 - up],
            [14.0, 15.0],
        ],
    );
    let all = lines(&all);
    for (k, (left, has)) in rated("held", &all, 3.0, 4.0).iter().enumerate() {
        assert_eq!(*has, all[k].p[0].abs() > 20.0, "bend {k}: {left}");
    }
}

/// Rounds that are too small for the tool, in flats, with their points rounded to 0.1, 0.01 and
/// 0.001 mm.
fn rounded_points(grid: f64) {
    for (size, n, least) in [
        (0.5, 20, 0.9),
        (1.0, 20, 0.7),
        (2.0, 30, 0.3),
        (2.5, 12, 0.1),
    ] {
        for shift in [0.0, 0.0337] {
            let all = stepped(&square(), &|_, t| on_round(t, n, size));
            let moved: Vec<Pt> = all
                .iter()
                .map(|q| line(q.p[0] + shift, q.p[1] - 0.7 * shift))
                .collect();
            let name = format!("grid-{grid}-R{size}-{n}-{shift}");
            sharp(&name, &on_grid(&moved, grid), 3.0, least);
        }
    }
}

#[test]
fn points_rounded_to_a_tenth_keep_the_corner() {
    rounded_points(0.1);
}

#[test]
fn points_rounded_to_a_hundredth_keep_the_corner() {
    rounded_points(0.01);
}

#[test]
fn points_rounded_to_a_thousandth_keep_the_corner() {
    rounded_points(0.001);
}

/// Tips with a root that is a little too small for the R3 tool, or much, in flats that touch the
/// round and in chords.
fn tips(inside: f64) {
    for size in [0.3, 1.5, 2.5, 2.91] {
        for n in [5, 15, 30] {
            let name = format!("tip-{inside}-R{size}-{n}");
            // By hand: a round of `size` holds the R3 tool (3 - size) (1 / sin(half) - 1) off.
            let least = (3.0 - size) * (1.0 / (inside / 2.0).to_radians().sin() - 1.0) - 0.01;
            if least < LIMIT {
                continue;
            }
            sharp(&name, &tip(inside, &|t| on_round(t, n, size)), 3.0, least);
            let cut = |t: f64| chords(t, &vec![1.0; n], size);
            // The end of a round in chords lies less deep in the tip.
            sharp(&format!("{name}-chords"), &tip(inside, &cut), 3.0, LIMIT);
        }
    }
}

#[test]
fn a_tip_of_10_degrees_with_too_small_a_root_is_a_corner() {
    tips(10.0);
}

#[test]
fn a_tip_of_20_degrees_with_too_small_a_root_is_a_corner() {
    tips(20.0);
}

#[test]
fn a_tip_of_30_degrees_with_too_small_a_root_is_a_corner() {
    tips(30.0);
}

#[test]
fn tips_of_45_and_60_degrees_with_too_small_a_root_are_corners() {
    tips(45.0);
    tips(60.0);
}

/// True fillets have no sharp corner at all, and a round that the tool fits into none in flats.
#[test]
fn right_rounds_in_tips_and_squares_are_quiet() {
    for inside in [10.0, 30.0, 45.0, 60.0] {
        for r in [0.5, 1.0, 3.0] {
            for grow in [1.0, 1.05, 1.3] {
                let size = r * grow;
                for n in [12, 30] {
                    let name = format!("right-{inside}-R{size}-{n}");
                    // The two wide corners of the wedge are sharp.
                    let quiet = |name: &str, all: &[Pt]| {
                        for (k, (left, has)) in rated(name, all, r, 4.0).iter().enumerate() {
                            assert!(!has || all[k].p[0] > -1.0, "{name}, bend {k}: {left}");
                        }
                    };
                    quiet(&name, &tip(inside, &|t| on_round(t, n, size)));
                    let cut = |t: f64| chords(t, &vec![1.0; n], size);
                    quiet(&format!("{name}-chords"), &tip(inside, &cut));
                }
            }
        }
    }
}

#[test]
fn true_fillets_and_small_tools_in_right_rounds_are_quiet() {
    for r in [0.5, 1.0, 3.0] {
        for grow in [1.0, 1.2, 2.0] {
            let size = r * grow;
            let (x, y) = (25.0, 15.0);
            let (a, b) = (x - size, y - size);
            let fillets = [
                arc(-x, b, [-a, b], false),
                line(-a, y),
                arc(a, y, [a, b], false),
                line(x, b),
                arc(x, -b, [a, -b], false),
                line(a, -y),
                arc(-a, -y, [-a, -b], false),
                line(-x, -b),
            ];
            quiet(&format!("fillet-R{size}"), &fillets, r);
            for n in [6, 20] {
                let round = stepped(&square(), &|_, t| on_round(t, n, size));
                quiet(&format!("flats-R{size}-{n}"), &round, r);
                let cut = stepped(&square(), &|_, t| chords(t, &vec![1.0; n], size));
                quiet(&format!("chords-R{size}-{n}"), &cut, r);
            }
        }
    }
}
