//! A drill needs its whole circle free on its way to a hole (CamCraftLabs#1617): a thin bar over the
//! hole, wherever it lies, and a mouth that is a little smaller than the hole both stop it, on a
//! coarse and on a fine mesh, and a plain hole stays free on both.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::plate::{Bar, plate};
use stepgen::turned::bored;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];
/// Hole diameter and a tool radius that is no smaller than the hole: the hole is a drill's.
const HOLES: [(f64, f64); 3] = [(3.0, 3.0), (5.0, 3.0), (15.0, 8.0)];

fn rate(text: &str, mesh: Option<f64>, tool_min_radius: f64) -> Analysis {
    let b = match mesh {
        None => step::read(text),
        Some(within) => step::read_within(text, within),
    };
    let s = Settings {
        tool_min_radius,
        ..Settings::default()
    };
    analyze("part", &b.expect("a part"), &s).expect("an analysis")
}

/// The round walls that are said to be out of reach, in the words of the finding.
fn hidden(a: &Analysis) -> Vec<&str> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == "MACH-UNDERCUT" && f.what.contains("cylinder face"))
        .map(|f| f.what.as_str())
        .collect()
}

/// A plate 24 x 24 x 10 with a hole of `d` in its middle, and a bar 0.3 wide, 2 mm over it, that is
/// `long` long and starts `off` beside the axis.
fn barred(d: f64, off: f64, long: f64) -> String {
    let bar: Bar = (
        [12.0 + off, 12.0 - long / 2.0, 12.0],
        [12.3 + off, 12.0 + long / 2.0, 14.0],
    );
    plate([24.0, 24.0, 10.0], &[(12.0, 12.0, d / 2.0)], &[bar])
}

/// The bars that a drill of `d` is said to get past, one that ends in its circle, sticks out of it
/// or has only a corner in it: there must be none.
fn bars_that_pass(d: f64, tool: f64) -> Vec<String> {
    let mut wrong = Vec::new();
    for mesh in MESHES {
        for share in [-0.9, -0.3, 0.0, 0.1, 0.3, 0.6, 0.7, 0.95] {
            for long in [0.3, 0.4 * d, 1.1 * d, 1.5 * d] {
                let off = share * d / 2.0;
                let a = rate(&barred(d, off, long), mesh, tool);
                if !hidden(&a).iter().any(|w| w.contains("100%")) {
                    wrong.push(format!("D{d}, {mesh:?}: bar {long} long at {off}"));
                }
            }
        }
    }
    wrong
}

#[test]
fn a_thin_bar_over_a_hole_of_3_stops_the_drill_wherever_it_lies() {
    assert_eq!(bars_that_pass(3.0, 3.0), Vec::<String>::new());
}

#[test]
fn a_thin_bar_over_a_hole_of_5_stops_the_drill_wherever_it_lies() {
    assert_eq!(bars_that_pass(5.0, 3.0), Vec::<String>::new());
}

#[test]
fn a_thin_bar_over_a_hole_of_15_stops_the_drill_wherever_it_lies() {
    assert_eq!(bars_that_pass(15.0, 8.0), Vec::<String>::new());
}

/// A bar beside the hole leaves the way free, however near it is.
#[test]
fn a_bar_beside_the_hole_does_not() {
    for (d, tool) in HOLES {
        for mesh in MESHES {
            for gap in [0.01, 0.1, 1.0] {
                for off in [d / 2.0 + gap, -d / 2.0 - gap - 0.3] {
                    let a = rate(&barred(d, off, 1.5 * d), mesh, tool);
                    assert!(hidden(&a).is_empty(), "D{d}, {mesh:?}: bar at {off}");
                }
            }
        }
    }
}

/// The mouth is a round hole of its own, `share` of the size of the hole under it.
#[test]
fn a_mouth_a_little_smaller_than_the_hole_stops_the_drill() {
    let mut wrong = Vec::new();
    for (d, tool) in HOLES {
        for mesh in MESHES {
            for share in [0.9, 0.95, 0.97, 0.98, 0.9867, 0.99, 0.995] {
                let (r, m) = (d / 2.0, share * d / 2.0);
                let text = bored(20.0, &[(m, 20.0), (m, 12.0), (r, 12.0), (r, 0.0)]);
                let a = rate(&text, mesh, tool);
                // The wall under the mouth; the mouth itself is drilled.
                let walls = hidden(&a);
                if walls.len() != 1 || !walls[0].contains("100%") {
                    wrong.push(format!("D{d}, {mesh:?}, mouth {share}: {walls:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// The flats of the mesh are no metal: a mouth of the same size or a hair wider is free, and so are
/// a countersink, also over a next step a hair wider, and holes close to each other.
#[test]
fn the_flats_of_the_mesh_do_not_stop_the_drill() {
    for (d, tool) in HOLES {
        for mesh in MESHES {
            let r = d / 2.0;
            for share in [1.001, 1.005, 1.01, 1.02, 1.5] {
                let m = share * r;
                let text = bored(20.0, &[(m, 20.0), (m, 12.0), (r, 12.0), (r, 0.0)]);
                let a = rate(&text, mesh, tool);
                assert!(hidden(&a).is_empty(), "D{d}, {mesh:?}, mouth {share}");
            }
            let sunk = bored(20.0, &[(2.0 * r, 20.0), (r, 20.0 - r), (r, 0.0)]);
            assert!(
                hidden(&rate(&sunk, mesh, tool)).is_empty(),
                "D{d}, {mesh:?}"
            );
            // A hair wider, a short cone and the hole: the cone has points along the flats of both.
            for share in [1.005, 1.01, 1.02] {
                let (m, low) = (share * r, 12.0 - 0.1 * r);
                let text = bored(20.0, &[(m, 20.0), (m, 12.0), (r, low), (r, 0.0)]);
                let a = rate(&text, mesh, tool);
                assert!(hidden(&a).is_empty(), "D{d}, {mesh:?}, step {share}");
            }
            let near: Vec<(f64, f64, f64)> = (0..4)
                .map(|i| {
                    (
                        10.0 + f64::from(i) * (d + 0.05),
                        12.0 + 0.3 * f64::from(i),
                        r,
                    )
                })
                .collect();
            let row = plate([80.0, 30.0, 10.0], &near, &[]);
            assert!(hidden(&rate(&row, mesh, tool)).is_empty(), "D{d}, {mesh:?}");
        }
    }
}

/// A short bar whose corners both lie just outside the circle, `into` mm of it inside: in the band
/// where the flats of a coarse rim lie, but it is no flat.
fn short_bar(d: f64, wide: f64, into: f64, mesh: Option<f64>, tool: f64) -> bool {
    let from = 15.0 + d / 2.0 - into;
    let bar: Bar = (
        [from, 15.0 - wide / 2.0, 12.0],
        [from + 0.4, 15.0 + wide / 2.0, 14.0],
    );
    let text = plate([30.0, 30.0, 10.0], &[(15.0, 15.0, d / 2.0)], &[bar]);
    let a = rate(&text, mesh, tool);
    hidden(&a).iter().any(|w| w.contains("100%"))
}

/// The bars of the reviews of #1624, up to the widest that got past, and the least that is found:
/// one that reaches in by 2 thousandths of the radius, or 2 um on a hole under D2.
#[test]
fn a_short_bar_at_the_rim_stops_the_drill() {
    let mut wrong = Vec::new();
    for (d, tool, bars) in [
        (1.0, 3.0, vec![(0.1, 0.002), (0.2, 0.005)]),
        (3.0, 3.0, vec![(0.4, 0.003), (0.4, 0.01), (0.6, 0.018)]),
        (5.9, 3.0, vec![(0.4, 0.006), (1.18, 0.035)]),
        (15.0, 8.0, vec![(1.0, 0.015), (3.0, 0.09)]),
        (15.0, 16.0, vec![(2.0, 0.05)]),
    ] {
        for mesh in MESHES {
            for (wide, into) in &bars {
                if !short_bar(d, *wide, *into, mesh, tool) {
                    wrong.push(format!("D{d}, {mesh:?}: {wide} wide, {into} in"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// The time of a plate with 100 holes of D2, best of 5: run it in a release build with
/// `--ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a test"]
fn time_of_a_plate_with_a_hundred_holes() {
    let at = |i: usize| 10.0 + 10.0 * i as f64;
    let holes: Vec<(f64, f64, f64)> = (0..100).map(|i| (at(i % 10), at(i / 10), 1.0)).collect();
    let b = step::read(&plate([110.0, 110.0, 10.0], &holes, &[])).expect("the plate");
    let six = Settings {
        directions: vec![
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
        ],
        ..Settings::default()
    };
    for (name, s) in [("top", Settings::default()), ("six sides", six)] {
        let once = || {
            let start = std::time::Instant::now();
            let a = analyze("plate", &b, &s).expect("an analysis");
            assert!(hidden(&a).is_empty());
            start.elapsed().as_secs_f64()
        };
        let best = (0..5).map(|_| once()).fold(f64::MAX, f64::min);
        println!("{name}: {best:.3} s");
    }
}
