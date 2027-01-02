//! Nothing is said about a small hole only after a proof that its drill has a free way
//! (CamCraftLabs#1617, drill_proof.rs). Bores with something of each face kind in them or over them:
//! where the drill does not pass, the wall under it is out of reach or the hole is "not judged".
//! Provenance: our own parts; the right answer comes from their numbers.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::ops::Range;
use stepgen::bore::{Side, TALL, bore, throat};
use stepgen::dice::Dice;
use stepgen::leaning::Leaning;
use stepgen::lids::{Lid, Shape};
use stepgen::mouths::{Mouth, Top};
use stepgen::sloped::Along;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];

struct Case {
    /// The kind of the thing in the bore.
    kind: &'static str,
    name: String,
    text: String,
    mesh: Option<f64>,
    r: f64,
    /// A drill gets down.
    free: bool,
}

/// What is said about the lowest wall of the bore, which is face 0.
fn said(c: &Case) -> &'static str {
    let b = match c.mesh {
        None => step::read(&c.text),
        Some(within) => step::read_within(&c.text, within),
    };
    // The reader says so aloud: a flat ring 0.003 mm wide on the 5 um mesh, for example.
    let Ok(b) = b else {
        return "not read";
    };
    let s = Settings {
        tool_min_radius: if c.r < 2.95 { 3.0 } else { 8.0 },
        ..Settings::default()
    };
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

/// Rates the parts `all` in four threads. None is silent where the drill does not pass, and none is
/// an undercut where it does. Gives how often each answer comes, by kind.
fn judge(all: Range<u64>, case: fn(u64) -> Option<Case>) -> BTreeMap<String, usize> {
    let threads: Vec<_> = (0..4)
        .map(|k| {
            let own = all.clone().skip(k).step_by(4).filter_map(case);
            std::thread::spawn(move || own.map(|c| (said(&c), c)).collect::<Vec<_>>())
        })
        .collect();
    let (mut count, mut wrong) = (BTreeMap::new(), Vec::new());
    for (said, c) in threads.into_iter().flat_map(|t| t.join().expect("a list")) {
        let way = if c.free { "free" } else { "metal" };
        *count
            .entry(format!("{way}, {}: {said}", c.kind))
            .or_default() += 1;
        let right = if c.free { "nothing" } else { "will fail" };
        if ![right, "not judged", "not read"].contains(&said) {
            wrong.push(format!("{said}: {}", c.name));
        }
    }
    println!("{count:#?}");
    assert!(
        wrong.is_empty(),
        "{count:#?}, {} wrong: {wrong:#?}",
        wrong.len()
    );
    count
}

fn throated(r: f64, near: f64, tube: f64, mesh: Option<f64>) -> Case {
    Case {
        kind: "throat",
        name: format!("r {r:.3}, {near:.4} free, tube {tube:.3}, {mesh:?}"),
        text: throat(r, near, tube),
        mesh,
        r,
        free: near >= r,
    }
}

/// The four parts of the triage of #1624 (#1659, point 1): the bore, free in its throat, the tube.
#[test]
fn the_four_throats_of_the_triage_are_not_silent() {
    for mesh in MESHES {
        for (bore, free, tube) in [
            (3.0, 2.98, 1.0),
            (5.0, 4.96, 3.0),
            (5.9, 5.86, 3.0),
            (10.0, 9.87, 8.0),
        ] {
            let c = throated(bore / 2.0, free / 2.0, tube, mesh);
            let said = said(&c);
            assert!(
                said == "will fail" || said == "not judged",
                "{said}: {}",
                c.name
            );
        }
    }
}

/// Throats that reach in by 0.008 to 0.05 mm in bores of D1.2 to D10: 165 on each mesh, as many as
/// in the triage.
fn of_165(seed: u64) -> Option<Case> {
    let (i, mesh) = (seed as usize % 165, MESHES[seed as usize / 165]);
    let bore = [1.2, 2.0, 3.0, 4.0, 5.0, 5.9, 10.0][i % 7];
    let into = [0.008, 0.015, 0.03, 0.05][i / 7 % 4];
    let tube = [0.3, 1.0, 3.0, 8.0, 15.0, 20.0][i / 28];
    // No throat is longer than the bore: 2 sqrt(2 tube into) is 2.9 at most.
    Some(throated(bore / 2.0, bore / 2.0 - into, tube, mesh))
}

#[test]
fn no_rounded_throat_in_a_bore_is_silent() {
    judge(0..330, of_165);
}

/// How far something reaches into the circle of the radius `r`: most often next to nothing. What is
/// nearer than 0.001 mm, or 0.1 % of a radius over 1 mm, counts as nothing (drill_room.rs).
fn depth(d: &mut Dice, r: f64) -> f64 {
    d.scale(2e-3 * r.max(1.0), 0.5 * r)
}

/// A bore with a part of its side nearer to the axis, or wider, by `into`.
fn inside(d: &mut Dice, r: f64) -> (&'static str, Vec<(f64, f64, Side)>, bool) {
    let straight = |r: f64, z: f64| (r, z, Side::Straight);
    let (low, into) = (d.from(3.0, 8.0), depth(d, r));
    let (near, h) = (r - into, d.scale(0.05, 4.0));
    let wider = r + into;
    let (kind, free, mut line) = match (d.roll() * 8.0) as usize {
        0 | 1 => {
            let tube = into * d.scale(0.55, 400.0);
            let tube = tube.min(20.0 / into).min(30.0);
            let tall = (tube * tube - (tube - into) * (tube - into))
                .max(0.0)
                .sqrt();
            if into >= tube || 2.0 * tall > 10.0 {
                return inside(d, r);
            }
            let line = vec![(r, low, Side::Throat(tube)), straight(r, low + 2.0 * tall)];
            ("throat", false, line)
        }
        2 => {
            let line = vec![
                straight(r, low),
                straight(near, low + h),
                straight(r, low + 2.0 * h),
            ];
            ("two cones", false, line)
        }
        3 => {
            let line = vec![
                straight(r, low),
                straight(near, low),
                straight(near, low + h),
            ];
            ("plane lip", false, line)
        }
        4 => {
            let line = vec![
                straight(r, low),
                straight(near, low + h),
                straight(near, low + h + 0.5),
            ];
            ("cone and lip", false, line)
        }
        5 => {
            let ball = r * d.scale(1.001, 4.0);
            let half = |r: f64| (ball * ball - r * r).sqrt();
            let up = low + half(near) - half(r);
            let line = vec![
                (r, low, Side::Ball(ball)),
                straight(near, up),
                straight(near, up + 0.5),
            ];
            ("ball", false, line)
        }
        6 => {
            let line = vec![
                straight(r, low),
                straight(wider, low + h),
                straight(r, low + 2.0 * h),
            ];
            ("wider cones", true, line)
        }
        _ => {
            let line = vec![
                straight(r, low),
                straight(wider, low),
                straight(wider, low + h),
            ];
            ("groove", true, line)
        }
    };
    line.insert(0, straight(r, 0.0));
    let (last, high) = line.last().map(|p| (p.0, p.1)).expect("a point");
    if last != r {
        line.push(straight(r, high));
    }
    line.push(straight(r, TALL));
    (kind, line, free)
}

/// A loose body of each kind over a level hole that reaches in by `into`.
fn over(d: &mut Dice, r: f64) -> (&'static str, Lid) {
    let (near, turn) = (r - depth(d, r), d.from(0.0, TAU));
    let size = r * d.scale(0.1, 4.0);
    let (kind, shape) = match (d.roll() * 13.0) as usize {
        0 => ("box", Shape::Box(size, r * d.scale(0.1, 4.0))),
        1 => ("pin", Shape::Pin(size)),
        2 => ("plug", Shape::Plug(size, d.roll() < 0.5)),
        3 => ("rod", Shape::Rod(size.min(3.0 * r))),
        4 => ("collar", Shape::Collar(r * d.from(1.02, 4.0))),
        5 => {
            let low = r * d.from(1.02, 3.0);
            ("flare", Shape::Flare(low, low + d.scale(0.01, 2.0)))
        }
        6 => {
            let rim = r * d.from(1.0, 1.5) + 0.05;
            (
                "piece",
                Shape::Piece(rim, 0.3 * (rim - near) * d.roll(), true),
            )
        }
        7 => ("ring", Shape::Ring(size)),
        8 => {
            let side = [d.from(100.0, 170.0), d.from(190.0, 260.0)];
            ("ring in two", Shape::Strips(size, side))
        }
        9 => ("ball over", Shape::Ball(size)),
        10 => ("lens", Shape::Lens(size, size * d.scale(1.05, 20.0))),
        11 => {
            let bulge = size * d.scale(0.01, 0.5);
            (
                "spline box",
                Shape::Bulge(size, r * d.from(0.5, 3.0), bulge),
            )
        }
        _ => {
            let (tube, lean) = (r * d.scale(0.1, 2.0), d.scale(0.1, 15.0));
            let far = near + tube;
            let ring = Leaning {
                far,
                tube,
                lean,
                parts: 1,
            };
            // The middle of a leaning ring lies on the axis here.
            return ("leaning ring", lid(Shape::Leaning(ring), 0.0, turn));
        }
    };
    (kind, lid(shape, near, turn))
}

fn lid(shape: Shape, near: f64, turn: f64) -> Lid {
    Lid { shape, near, turn }
}

/// A bore of D1 to D15 with something in it or over it.
fn random(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xE000_002B));
    let r = d.scale(1.0, 15.0) / 2.0;
    let mesh = MESHES[seed as usize % 2];
    if d.roll() < 0.5 {
        let (kind, line, free) = inside(&mut d, r);
        return Case {
            kind,
            name: format!("{seed}: {line:?}, {mesh:?}"),
            text: bore(&line),
            mesh,
            r,
            free,
        };
    }
    let (kind, body) = over(&mut d, r);
    let hole = Mouth {
        r,
        top: Top::Slope(0.0),
        sink: None,
        along: Along::Angle,
    };
    let free = match body.shape {
        Shape::Leaning(ring) => ring.nearest(0.0) >= r,
        _ => false,
    };
    Case {
        kind,
        name: format!("{seed}: r {r:.3}, {body:?}, {mesh:?}"),
        text: hole.text(&[body], d.pick(&[0.01, 1.0])),
        mesh,
        r,
        free,
    }
}

/// The same without what takes seconds for one part: loose rings, balls and lenses on the 5 um mesh.
/// `random_holes` and `rims_in_doubt` have some of them.
fn quick(seed: u64) -> Option<Case> {
    let c = random(seed);
    let round = ["ring", "ring in two", "leaning ring", "ball over", "lens"];
    (c.mesh.is_none() || !round.contains(&c.kind)).then_some(c)
}

#[test]
fn metal_in_a_random_bore_is_never_silent() {
    judge(0..400, quick);
}

/// Run it with `--release -- --ignored --nocapture`.
#[test]
#[ignore = "thousands of bores take minutes"]
fn thousands_of_random_bores() {
    judge(10_000..18_000, quick);
}
