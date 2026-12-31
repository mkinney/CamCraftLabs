//! Upright holes of random size, mouth and mesh, with and without a body over a part of them
//! (CamCraftLabs#1617). The right answer comes from the numbers of the part: a body that comes
//! nearer to the axis than the radius of the hole stops the drill, and nothing else does.
//! Provenance: our own parts.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use std::collections::BTreeMap;
use std::fmt::Write;
use stepgen::lids::{Lid, Shape};
use stepgen::mouths::{Mouth, Top};
use stepgen::sloped::Along;

/// SplitMix64 (Steele, Lea and Flood, 2014): the same numbers on each machine.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn from(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.roll()
    }
    /// As many between 0.01 and 0.1 as between 0.1 and 1.
    fn scale(&mut self, a: f64, b: f64) -> f64 {
        (self.from(a.ln(), b.ln())).exp()
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.roll() * of.len() as f64) as usize % of.len()]
    }
}

/// What lies over a hole.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Over {
    Nothing,
    Beside,
    Metal,
}

struct Case {
    name: String,
    text: String,
    mesh: Option<f64>,
    tool: f64,
    over: Over,
}

fn mouth(d: &mut Dice) -> Mouth {
    loop {
        let r = d.scale(1.0, 15.0) / 2.0;
        let top = match (d.roll() * 4.0) as usize {
            0 => Top::Slope(0.0),
            1 => Top::Slope(d.from(1.0, 45.0)),
            2 => {
                let bar = d.from(18.0, 60.0);
                Top::Bar(bar, d.from(0.0, 0.95 * (bar - 15.0)))
            }
            _ => Top::Round(d.scale(0.05, 3.0)),
        };
        let sunk = d.roll() < 0.6 && !matches!(top, Top::Round(_));
        let sink = sunk.then(|| {
            (
                d.pick(&[60.0, 82.0, 90.0, 100.0, 118.0, 120.0]),
                d.scale(0.01, 2.0),
            )
        });
        let along = d.pick(&[Along::Length, Along::Angle]);
        let m = Mouth {
            r,
            top,
            sink,
            along,
        };
        if sink.is_none() || m.cone().is_some() {
            return m;
        }
    }
}

/// A body that reaches `into` mm into the circle of the hole, or stays out of it when below 0.
fn lid(d: &mut Dice, r: f64, into: f64) -> Lid {
    let shape = match (d.roll() * 6.0) as usize {
        0 => Shape::Box(r * d.scale(0.05, 4.0), r * d.scale(0.1, 4.0)),
        1 => Shape::Pin(r * d.scale(0.1, 6.0)),
        2 => Shape::Rod(r * d.scale(0.1, 3.0)),
        3 => Shape::Plug(r * d.scale(0.1, 6.0), d.roll() < 0.5),
        4 => Shape::Collar(r * d.from(1.02, 4.0)),
        _ => {
            let rim = r * d.from(1.0, 1.5) + (-into).max(0.0) + 0.05;
            // The lower edge of the side stays inside the disc.
            let room = rim - (r - into).max(-0.9 * r);
            Shape::Piece(rim, d.pick(&[0.0, 0.5]) * room * d.roll(), d.roll() < 0.5)
        }
    };
    // A collar has its rim round the axis.
    let near = match shape {
        Shape::Collar(rim) => (r - into).clamp(0.05 * r, rim),
        Shape::Piece(..) => (r - into).max(-0.9 * r),
        _ => r - into,
    };
    let turn = d.from(0.0, std::f64::consts::TAU);
    Lid { shape, near, turn }
}

fn case(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x1000_0001));
    let m = mouth(&mut d);
    let over = match d.roll() {
        x if x < 0.5 => Over::Nothing,
        x if x < 0.6 => Over::Beside,
        _ => Over::Metal,
    };
    // 0.001 mm, or 0.1 % of a radius over 1 mm, counts as nothing (drill_room.rs).
    let least = 2e-3 * m.r.max(1.0);
    let into = match over {
        Over::Beside => -d.scale(1e-3, m.r),
        _ => d.scale(least, 2.0 * m.r),
    };
    let body = lid(&mut d, m.r, into);
    let lids: &[Lid] = if over == Over::Nothing { &[] } else { &[body] };
    let gap = d.pick(&[0.01, 1.0]);
    let mesh = d.pick(&[None, Some(5e-3)]);
    let body = if lids.is_empty() {
        String::new()
    } else {
        format!("{body:?} {into:.4} in")
    };
    Case {
        name: format!("{seed}: {m:?} {mesh:?} {body}"),
        text: m.text(lids, gap),
        mesh,
        tool: if m.r < 2.95 { 3.0 } else { 8.0 },
        over,
    }
}

fn rate(c: &Case) -> Analysis {
    let b = match c.mesh {
        None => step::read(&c.text),
        Some(within) => step::read_within(&c.text, within),
    };
    let s = Settings {
        tool_min_radius: c.tool,
        ..Settings::default()
    };
    analyze("part", &b.unwrap_or_else(|e| panic!("{}: {e}", c.name)), &s).expect("an analysis")
}

/// What is said about the way of the drill to the wall, which is face 0.
fn said(a: &Analysis) -> &'static str {
    let of = |rule: &'static str| a.report.findings.iter().filter(move |f| f.rule_id == rule);
    let wall = of("MACH-UNDERCUT").find(|f| f.what.contains("cylinder face 0 "));
    match wall {
        Some(f) if f.severity == Severity::WillFail => "will fail",
        Some(_) => "undercut",
        None if of("MACH-NOT-JUDGED").next().is_some() => "not judged",
        None => "nothing",
    }
}

/// The answers for the holes `seeds` by what lies over them, and the wrong ones: metal with no
/// word, or an undercut where there is none.
fn judge(seeds: std::ops::Range<u64>) -> (BTreeMap<String, usize>, Vec<String>) {
    let (mut count, mut wrong) = (BTreeMap::new(), Vec::new());
    for seed in seeds {
        let c = case(seed);
        let said = said(&rate(&c));
        *count.entry(format!("{:?}: {said}", c.over)).or_default() += 1;
        let bad = match c.over {
            Over::Metal => said == "nothing",
            _ => said == "will fail" || said == "undercut",
        };
        if bad {
            wrong.push(format!("{said}: {}", c.name));
        }
    }
    (count, wrong)
}

#[test]
fn random_holes_are_judged_right_or_not_at_all() {
    let (count, wrong) = judge(0..240);
    assert!(
        wrong.is_empty(),
        "{count:#?} {} wrong: {wrong:#?}",
        wrong.len()
    );
}

/// The plain hole of the radius `r` in a level top, with a ring about its axis 1 mm over it that has
/// `near` free inside and a tube of the radius `tube`.
fn ringed(r: f64, near: f64, tube: f64, mesh: Option<f64>) -> Case {
    let hole = Mouth {
        r,
        top: Top::Slope(0.0),
        sink: None,
        along: Along::Angle,
    };
    let shape = Shape::Ring(tube);
    let ring = Lid {
        shape,
        near,
        turn: 0.0,
    };
    Case {
        name: format!(
            "D{:.3}, D{:.3} free, tube {tube:.3}, {mesh:?}",
            2.0 * r,
            2.0 * near
        ),
        text: hole.text(&[ring], 1.0),
        mesh,
        tool: if r < 2.95 { 3.0 } else { 8.0 },
        over: if near < r { Over::Metal } else { Over::Beside },
    }
}

/// The four rings of the triage of #1624 (hole, free in the ring, radius of the tube). All corners
/// of such a ring lie on its seam, one circle, which does not tell where its tube is.
#[test]
fn a_whole_ring_over_a_hole_stops_the_drill() {
    let rings = [
        (3.0, 1.5, 1.5),
        (3.0, 1.8, 1.5),
        (5.0, 3.0, 1.2),
        (5.0, 3.5, 1.0),
    ];
    let mut wrong = Vec::new();
    for (hole, free, tube) in rings {
        for mesh in [None, Some(5e-3)] {
            let c = ringed(hole / 2.0, free / 2.0, tube, mesh);
            let said = said(&rate(&c));
            if said != "will fail" {
                wrong.push(format!("{said}: {}", c.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// The rings `seeds` that are judged wrong: each reaches in by 5 to 60 % of the radius and must
/// be found, or with `beside` stays out by 1 to 60 % of it and leaves the drill its way. Each second
/// one is on the 5 um mesh.
fn wrong_rings(seeds: std::ops::Range<u64>, beside: bool) -> Vec<String> {
    let mut wrong = Vec::new();
    for seed in seeds {
        let mut d = Dice(seed.wrapping_mul(0x2000_0003));
        let r = d.scale(1.0, 15.0) / 2.0;
        let into = if beside {
            -d.from(0.01, 0.6)
        } else {
            d.from(0.05, 0.6)
        };
        let tube = r * d.scale(0.1, 3.0);
        let mesh = [None, Some(5e-3)][seed as usize % 2];
        let c = ringed(r, r * (1.0 - into), tube, mesh);
        let said = said(&rate(&c));
        if said != if beside { "nothing" } else { "will fail" } {
            wrong.push(format!("{said}: {seed}, {}", c.name));
        }
    }
    wrong
}

#[test]
fn random_rings_are_seen() {
    let wrong = wrong_rings(90..130, false);
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

#[test]
fn rings_beside_the_drill_leave_it_free() {
    let wrong = wrong_rings(600..620, true);
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// 600 rings over the hole and 200 beside it: run it with `--release -- --ignored`.
#[test]
#[ignore = "800 rings take minutes"]
fn six_hundred_random_rings() {
    let threads: Vec<_> = (0..4)
        .map(|k| {
            std::thread::spawn(move || {
                let mut wrong = wrong_rings(150 * k..150 * (k + 1), false);
                wrong.extend(wrong_rings(600 + 50 * k..650 + 50 * k, true));
                wrong
            })
        })
        .collect();
    let all = threads.into_iter().map(|t| t.join().expect("a list"));
    let wrong: Vec<String> = all.flatten().collect();
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// The large set: run it with `--release -- --ignored --nocapture`.
#[test]
#[ignore = "4000 holes take minutes"]
fn four_thousand_random_holes() {
    let threads: Vec<_> = (0..4)
        .map(|k| std::thread::spawn(move || judge(100_000 + 1000 * k..101_000 + 1000 * k)))
        .collect();
    let (mut count, mut wrong) = (BTreeMap::<String, usize>::new(), Vec::new());
    for t in threads {
        let (c, w) = t.join().expect("a count");
        for (k, n) in c {
            *count.entry(k).or_default() += n;
        }
        wrong.extend(w);
    }
    let mut out = String::new();
    for (k, n) in &count {
        writeln!(out, "{k}: {n}").expect("a line");
    }
    for w in &wrong {
        writeln!(out, "{w}").expect("a line");
    }
    println!("{out}");
    assert!(wrong.is_empty(), "{} wrong", wrong.len());
}
