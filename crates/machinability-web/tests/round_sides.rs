//! Rounds about the axis of a small hole that are only a part of a ring (CamCraftLabs#1617): a
//! mouth whose round turns by a few degrees and runs out through a level or sloped top is no metal
//! in the way of the drill, and a ring over the hole is, also when the file writes it in two faces.
//! Provenance: our own parts; the right answer comes from their numbers.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::collections::BTreeMap;
use stepgen::dice::Dice;
use stepgen::lids::{Lid, Shape};
use stepgen::mouths::{Mouth, Top};
use stepgen::sloped::Along;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];

struct Case {
    name: String,
    text: String,
    mesh: Option<f64>,
    r: f64,
    /// A drill gets down.
    free: bool,
}

/// What is said about the wall of the hole, which is face 0.
fn said(c: &Case) -> &'static str {
    let b = match c.mesh {
        None => step::read(&c.text),
        Some(within) => step::read_within(&c.text, within),
    };
    let s = Settings {
        tool_min_radius: if c.r < 2.95 { 3.0 } else { 8.0 },
        ..Settings::default()
    };
    let b = b.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let a = analyze("part", &b, &s).expect("an analysis");
    let of = |rule: &'static str| a.report.findings.iter().filter(move |f| f.rule_id == rule);
    let wall = of("MACH-UNDERCUT").find(|f| f.what.contains("cylinder face 0 "));
    match wall {
        Some(f) if f.severity == Severity::WillFail => "will fail",
        Some(_) => "undercut",
        None if of("MACH-NOT-JUDGED").next().is_some() => "not judged",
        None => "nothing",
    }
}

/// How often each answer comes, and the cases with a wrong one.
fn judge(cases: impl Iterator<Item = Case>) -> (BTreeMap<&'static str, usize>, Vec<String>) {
    let (mut count, mut wrong) = (BTreeMap::new(), Vec::new());
    for c in cases {
        let said = said(&c);
        *count.entry(said).or_default() += 1;
        let right = if c.free { "nothing" } else { "will fail" };
        if said != right {
            wrong.push(format!("{said}: {}", c.name));
        }
    }
    (count, wrong)
}

fn none_wrong(cases: impl Iterator<Item = Case>) {
    let (count, wrong) = judge(cases);
    assert!(wrong.is_empty(), "{count:?}, wrong: {wrong:#?}");
}

/// The cases `all` in four threads.
fn none_wrong_of_many(all: std::ops::Range<u64>, case: fn(u64) -> Case) {
    let threads: Vec<_> = (0..4)
        .map(|k| {
            let own = all.clone().skip(k).step_by(4);
            std::thread::spawn(move || judge(own.map(case)))
        })
        .collect();
    let (mut count, mut wrong) = (BTreeMap::<_, usize>::new(), Vec::new());
    for t in threads {
        let (c, w) = t.join().expect("a count");
        for (k, n) in c {
            *count.entry(k).or_default() += n;
        }
        wrong.extend(w);
    }
    println!("{count:?}");
    assert!(wrong.is_empty(), "{count:?}, wrong: {wrong:#?}");
}

/// A hole of the diameter `d` whose mouth is a round of the radius `round`, from `deep` under the
/// top, which slopes by `slope` degrees. None when the round does not reach the top all round.
fn shallow(d: f64, round: f64, deep: f64, slope: f64, along: Along) -> Option<Mouth> {
    let m = Mouth {
        r: d / 2.0,
        top: Top::Shallow(slope, round, deep),
        sink: None,
        along,
    };
    m.turn().map(|_| m)
}

/// The part with nothing over the hole.
fn open(m: &Mouth, mesh: Option<f64>) -> Case {
    let turn = m.turn().unwrap_or(f64::NAN);
    Case {
        name: format!("{m:?}, turns {turn:.3} degrees, {mesh:?}"),
        text: m.text(&[], 1.0),
        mesh,
        r: m.r,
        free: true,
    }
}

/// The five parts of the review of #1624.
#[test]
fn a_shallow_round_on_a_slope_leaves_the_drill_free() {
    let parts = [
        (5.0, 20.0, 0.3, 5.0),
        (5.0, 40.0, 1.0, 10.0),
        (10.0, 100.0, 1.0, 5.0),
        (2.0, 10.0, 0.5, 5.0),
        (3.0, 20.0, 1.0, 20.0),
    ];
    let of = |(d, round, deep, slope)| shallow(d, round, deep, slope, Along::Angle).expect("a rim");
    let all = parts.into_iter().map(of);
    none_wrong(all.flat_map(|m| MESHES.map(|mesh| open(&m, mesh))));
}

/// Rounds that turn by a twentieth of a degree to 60 degrees, on level and sloped tops: on both
/// sides of each limit that the check has had (11, 4.6 and 2.3 degrees at D2, D5 and D10; 0.1).
#[test]
fn a_round_that_turns_by_any_angle_leaves_the_drill_free() {
    let mut all = Vec::new();
    for d in [2.0, 5.0, 10.0] {
        for slope in [0.0, 5.0, 20.0] {
            for turn in [
                0.05_f64, 0.09, 0.15, 0.5, 2.0, 2.6, 4.0, 5.2, 10.0, 13.0, 60.0,
            ] {
                // The top is this much higher at the upper side of the hole than at the axis.
                let rise = f64::to_radians(slope).tan() * d / 2.0;
                let deep = 1.3 * rise + 0.3;
                let round = (deep + rise) / turn.to_radians().sin();
                let m = shallow(d, round, deep, slope, Along::Angle);
                all.extend(m.map(|m| open(&m, MESHES[all.len() % 2])));
            }
        }
    }
    assert!(all.len() > 80, "{}", all.len());
    none_wrong(all.into_iter());
}

fn random_mouth(d: &mut Dice, slope: f64) -> Mouth {
    loop {
        let size = d.scale(1.0, 15.0);
        let rise = slope.to_radians().tan() * size / 2.0;
        let deep = rise * d.from(1.05, 2.0) + d.scale(0.02, 2.0);
        let round = d.scale(1.0, 300.0);
        let along = d.pick(&[Along::Length, Along::Angle]);
        if let Some(m) = shallow(size, round, deep, slope, along) {
            return m;
        }
    }
}

fn on_a_slope(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x3000_0005));
    let slope = d.from(0.5, 30.0);
    open(&random_mouth(&mut d, slope), MESHES[seed as usize % 2])
}

fn on_a_level(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x4000_0007));
    open(&random_mouth(&mut d, 0.0), MESHES[seed as usize % 2])
}

/// A level hole of the radius `r` with a ring 1 mm over it that has `near` free inside. Its tube
/// has the radius `tube` and is in two faces that meet at the angles `at`.
fn ringed(r: f64, near: f64, tube: f64, at: [f64; 2], mesh: Option<f64>) -> Case {
    let hole = Mouth {
        r,
        top: Top::Slope(0.0),
        sink: None,
        along: Along::Angle,
    };
    let ring = Lid {
        shape: Shape::Strips(tube, at),
        near,
        turn: 0.0,
    };
    Case {
        name: format!("r {r:.3}, {near:.3} free, tube {tube:.3} at {at:.1?}, {mesh:?}"),
        text: hole.text(&[ring], 1.0),
        mesh,
        r,
        free: near >= r,
    }
}

/// The ring of the review of #1624, and strips of 0.05 to 180 degrees all round the tube of another.
#[test]
fn a_ring_in_two_faces_stops_the_drill() {
    let review = MESHES.map(|mesh| ringed(2.0, 1.8, 2.0, [60.0, 75.0], mesh));
    let mut all = Vec::from(review);
    for (i, wide) in [0.05, 0.15, 1.0, 5.0, 15.0, 30.0, 60.0, 120.0, 180.0]
        .into_iter()
        .enumerate()
    {
        for k in 0..12 {
            let from = 30.0 * k as f64;
            let mesh = MESHES[(i + k) % 2];
            all.push(ringed(2.0, 1.6, 2.0, [from, from + wide], mesh));
        }
    }
    none_wrong(all.into_iter());
}

fn random_strips(seed: u64, beside: bool) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x5000_0009));
    let r = d.scale(1.0, 15.0) / 2.0;
    let into = if beside {
        -d.from(0.01, 0.6)
    } else {
        d.from(0.05, 0.6)
    };
    let (tube, from) = (r * d.scale(0.1, 3.0), d.from(0.0, 360.0));
    let at = [from, from + d.from(5.0, 60.0)];
    ringed(r, r * (1.0 - into), tube, at, MESHES[seed as usize % 2])
}

fn over(seed: u64) -> Case {
    random_strips(seed, false)
}

fn beside(seed: u64) -> Case {
    random_strips(seed, true)
}

#[test]
fn random_rings_in_two_faces_are_seen() {
    none_wrong((0..60).map(over));
}

#[test]
fn rings_in_two_faces_beside_the_drill_leave_it_free() {
    none_wrong((0..30).map(beside));
}

// The large sets: run them with `--release -- --ignored --nocapture`.

#[test]
#[ignore = "799 mouths take minutes"]
fn many_shallow_rounds_on_slopes() {
    none_wrong_of_many(0..799, on_a_slope);
}

#[test]
#[ignore = "400 mouths take minutes"]
fn many_shallow_rounds_on_a_level_top() {
    none_wrong_of_many(0..400, on_a_level);
}

#[test]
#[ignore = "1200 rings take minutes"]
fn twelve_hundred_rings_in_two_faces() {
    none_wrong_of_many(0..1200, over);
}

#[test]
#[ignore = "400 rings take minutes"]
fn many_rings_in_two_faces_beside_the_drill() {
    none_wrong_of_many(0..400, beside);
}
