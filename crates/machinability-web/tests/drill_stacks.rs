//! Small holes that are judged, and not only "not judged" (CamCraftLabs#1617): the proof that a drill
//! has a free way (drill_proof.rs) holds for steps, cones, rounds and dishes in a row over a bore,
//! for a hole beside the top of a dome and for one in a round bowl.
//! Provenance: our own parts, of the kinds that the triage of #1624 looked at; the right answer comes
//! from their numbers.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::ops::Range;
use stepgen::bore::{Side, TALL, bore};
use stepgen::dice::Dice;
use stepgen::domes::Dome;
use stepgen::sloped::Along;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];

struct Case {
    name: String,
    text: String,
    mesh: Option<f64>,
    r: f64,
    free: bool,
}

/// What is said about the lowest wall of the bore, which is face 0.
fn said(c: &Case) -> &'static str {
    let b = match c.mesh {
        None => step::read(&c.text),
        Some(within) => step::read_within(&c.text, within),
    };
    let b = b.unwrap_or_else(|e| panic!("{}: {e}", c.name));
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

/// Rates the parts `all` in four threads: none is wrong, and none is "not judged".
fn all_right(all: Range<u64>, case: fn(u64) -> Case) {
    let threads: Vec<_> = (0..4)
        .map(|k| {
            let own = all.clone().skip(k).step_by(4).map(case);
            std::thread::spawn(move || own.map(|c| (said(&c), c)).collect::<Vec<_>>())
        })
        .collect();
    let mut wrong = Vec::new();
    for (said, c) in threads.into_iter().flat_map(|t| t.join().expect("a list")) {
        if said != if c.free { "nothing" } else { "will fail" } {
            wrong.push(format!("{said}: {}", c.name));
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// One to three things in a row over a bore, each wider than what is under it. With `narrow`, the
/// bore under them closes to a lip that is narrower by this share of the radius.
fn stack(d: &mut Dice, narrow: Option<f64>, mesh: Option<f64>) -> Case {
    let r = d.scale(1.0, 10.0) / 2.0;
    let mut line = vec![(r, 0.0, Side::Straight)];
    let (mut wide, mut z) = (r, d.from(3.0, 5.0));
    if let Some(share) = narrow {
        let near = r * (1.0 - share);
        line.extend([(r, z, Side::Straight), (near, z, Side::Straight)]);
        (wide, z) = (near, z + 1.0);
    }
    for _ in 0..d.pick(&[1, 2, 3]) {
        let more = d.scale(0.03, 2.0);
        let by = match (d.roll() * 4.0) as usize {
            0 => {
                line.push((wide, z, Side::Straight));
                wide += more;
                Side::Straight
            }
            1 => {
                line.push((wide, z, Side::Straight));
                z += more * d.scale(0.3, 3.0);
                wide += more;
                Side::Straight
            }
            2 => {
                // A quarter of a tube that is tangent to the wall under it.
                line.push((wide, z, Side::Throat(more)));
                z += more;
                wide += more;
                Side::Straight
            }
            _ => {
                let ball = (wide + more) * d.from(1.02, 2.0);
                let half = |r: f64| (ball * ball - r * r).sqrt();
                line.push((wide, z, Side::Dish(ball)));
                z += half(wide) - half(wide + more);
                wide += more;
                Side::Straight
            }
        };
        line.push((wide, z, by));
        z += d.from(0.5, 2.0);
    }
    line.push((wide, TALL, Side::Straight));
    Case {
        name: format!("{line:?}, {mesh:?}"),
        text: bore(&line),
        mesh,
        r,
        free: narrow.is_none(),
    }
}

fn wider(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xF000_0035));
    stack(&mut d, None, MESHES[seed as usize % 2])
}

/// Narrower by 3 to 30 %.
fn narrow(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xF100_0037));
    let share = d.scale(0.03, 0.3);
    stack(&mut d, Some(share), MESHES[seed as usize % 2])
}

/// Narrower by 0.3 to 3 %.
fn just_narrow(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xF200_003B));
    let share = d.scale(0.003, 0.03);
    stack(&mut d, Some(share), MESHES[seed as usize % 2])
}

/// A hole beside the middle of a dome or a bowl, less than half a turn from its seam and off it
/// (#1650, #1691, #1710).
fn beside(d: &mut Dice) -> Dome {
    loop {
        let r = d.from(1.0, 2.95);
        let dome = Dome {
            r,
            ball: r * d.from(2.5, 6.0),
            off: r + d.from(0.05, 1.5),
            at: d.from(0.3, 3.0),
            along: d.pick(&[Along::Length, Along::Angle]),
        };
        let clear = dome.at.cos() < 0.0 || dome.off * dome.at.sin() > 1.3 * r + 0.05;
        if clear && dome.off + 1.3 * r < 0.9 * dome.ball {
            return dome;
        }
    }
}

/// Each second one has a counterbore.
fn domed(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xF300_003D));
    let (dome, mesh) = (beside(&mut d), MESHES[seed as usize / 2 % 2]);
    let (wide, deep) = (dome.r * d.from(1.05, 1.25), d.from(0.1, 1.0));
    let text = if seed.is_multiple_of(2) {
        dome.text()
    } else {
        dome.counterbored(wide.min(dome.off - 0.02).max(1.02 * dome.r), deep)
    };
    Case {
        name: format!("{seed}: {dome:?}, counterbore {wide:.3} {deep:.3}, {mesh:?}"),
        text,
        mesh,
        r: dome.r,
        free: true,
    }
}

fn bowled(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xF400_0041));
    let (half, mesh) = (beside(&mut d), MESHES[seed as usize % 2]);
    // The seam of a hollow ball runs the other way round.
    let bowl = Dome {
        at: -half.at,
        ..half
    };
    Case {
        name: format!("bowl {bowl:?}, {mesh:?}"),
        text: bowl.bowl(),
        mesh,
        r: bowl.r,
        free: true,
    }
}

#[test]
fn what_is_wider_over_a_bore_leaves_the_drill_free() {
    all_right(0..400, wider);
}

#[test]
fn a_narrower_place_under_a_stack_stops_the_drill() {
    all_right(0..182, narrow);
    all_right(0..193, just_narrow);
}

#[test]
fn a_hole_in_a_dome_or_a_bowl_is_judged() {
    all_right(0..198, domed);
    all_right(0..119, bowled);
}
