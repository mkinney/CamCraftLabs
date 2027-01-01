//! An upright hole with a countersink on a sloped face is drilled from the top, however narrow the
//! countersink is on the low side and however the mesh draws its rim (CamCraftLabs#1617); and a
//! piece of a disc over a hole is found, whatever its side is and however its flat faces are written.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::lids::{Lid, Shape};
use stepgen::mouths::{Mouth, Top};
use stepgen::sloped::Along;

/// The mesh of the reader, and one 5 um from the true edge at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];
/// Hole diameter and a tool radius that is no smaller than the hole: the hole is a drill's.
const HOLES: [(f64, f64); 6] = [
    (1.0, 3.0),
    (2.54, 3.0),
    (5.0, 3.0),
    (5.9, 3.0),
    (10.0, 8.0),
    (15.0, 8.0),
];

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

/// What is said about the way of the drill to the wall of the hole, which is face 0.
fn said(a: &Analysis) -> Vec<(Severity, &str)> {
    let all = a.report.findings.iter();
    all.filter(|f| {
        f.rule_id == "MACH-NOT-JUDGED"
            || (f.rule_id == "MACH-UNDERCUT" && f.what.contains("cylinder face 0 "))
    })
    .map(|f| (f.severity, f.what.as_str()))
    .collect()
}

/// Nothing is over any of these holes, so nothing is said. The number of holes looked at, and those
/// of which something is said: the cone
/// of 90 degrees does not come out of a slope of 45, nor that of 118 out of one over 31, and some
/// rims do not fit on the block.
fn drilled(
    along: Along,
    mesh: Option<f64>,
    widths: &[f64],
    slopes: &[f64],
) -> (usize, Vec<String>) {
    let (mut wrong, mut count) = (Vec::new(), 0);
    for (d, tool) in HOLES {
        for included in [82.0, 90.0, 118.0] {
            for slope in slopes {
                for width in widths {
                    let m = Mouth {
                        r: d / 2.0,
                        top: Top::Slope(*slope),
                        sink: Some((included, *width)),
                        along,
                    };
                    if m.cone().is_none() {
                        continue;
                    }
                    count += 1;
                    let a = rate(&m.text(&[], 0.0), mesh, tool);
                    if !said(&a).is_empty() {
                        wrong.push(format!(
                            "D{d}, {included}, {slope}, {width}: {:?}",
                            said(&a)
                        ));
                    }
                }
            }
        }
    }
    (count, wrong)
}

/// The two splits of the rim on one mesh, a few widths and slopes.
fn all_drilled(mesh: Option<f64>) {
    let widths = [0.01, 0.02, 0.07, 0.2, 0.5];
    let slopes = [0.0, 5.0, 20.0, 30.0, 40.0];
    for along in [Along::Length, Along::Angle] {
        let (count, wrong) = drilled(along, mesh, &widths, &slopes);
        assert!(
            wrong.is_empty(),
            "{} of {count} wrong: {wrong:#?}",
            wrong.len()
        );
        assert!(count > 300, "{count}");
    }
}

#[test]
fn a_narrow_countersink_on_a_slope_leaves_the_drill_its_way() {
    all_drilled(None);
}

#[test]
fn so_it_does_on_a_fine_mesh() {
    all_drilled(MESHES[1]);
}

/// The whole grid: run it with `--release -- --ignored --nocapture`.
#[test]
#[ignore = "takes minutes"]
fn every_countersink_on_every_slope() {
    let widths = [0.01, 0.02, 0.04, 0.07, 0.1, 0.15, 0.2, 0.3, 0.4, 0.5];
    let slopes: Vec<f64> = (0..=18).map(|i| 2.5 * f64::from(i)).collect();
    let mut all = 0;
    let mut bad = Vec::new();
    for mesh in MESHES {
        for along in [Along::Length, Along::Angle] {
            let (count, wrong) = drilled(along, mesh, &widths, &slopes);
            println!("{mesh:?}, {along:?}: {} of {count} wrong", wrong.len());
            all += count;
            bad.extend(wrong);
        }
    }
    println!("{} of {all} wrong", bad.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The side of the lid comes to a share of the radius from the axis, so the wall under it is out of
/// reach. An upright side, and one that leans, so that only its upper edge comes so near.
#[test]
fn a_piece_of_a_disc_over_the_hole_stops_the_drill() {
    let mut wrong = Vec::new();
    for (d, tool) in [(3.0, 8.0), (5.0, 8.0), (15.0, 8.0)] {
        let r = d / 2.0;
        for mesh in MESHES {
            for spline in [true, false] {
                for (share, lean) in [
                    (0.45, 0.0),
                    (0.7, 0.0),
                    (0.95, 0.0),
                    (0.55, 0.3),
                    (0.7, 0.3),
                    (0.9, 0.2),
                ] {
                    let lid = Lid {
                        shape: Shape::Piece(1.3 * r, lean * r, spline),
                        near: share * r,
                        turn: 0.4,
                    };
                    let m = Mouth {
                        r,
                        top: Top::Slope(0.0),
                        sink: None,
                        along: Along::Angle,
                    };
                    let a = rate(&m.text(&[lid], 1.0), mesh, tool);
                    let said = said(&a);
                    if !matches!(said[..], [(Severity::WillFail, w)] if w.contains("100%")) {
                        wrong.push(format!("D{d}, {mesh:?}, {lid:?}: {said:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// A pin, a round bar and the rim of a plate reach into the hole by less than the mesh cuts them
/// short, or stay just out of it: the true round decides.
#[test]
fn round_bodies_at_the_rim_are_judged_by_their_true_surface() {
    let mut wrong = Vec::new();
    for (d, tool) in HOLES {
        let r = d / 2.0;
        for mesh in MESHES {
            for shape in [
                Shape::Pin(3.0 * r),
                Shape::Rod(2.0 * r),
                Shape::Collar(2.5 * r),
            ] {
                for into in [0.003 * r.max(1.0), 0.01 * r + 0.002, -0.002, -0.01] {
                    let lid = Lid {
                        shape,
                        near: r - into,
                        turn: 1.1,
                    };
                    let m = Mouth {
                        r,
                        top: Top::Slope(0.0),
                        sink: Some((90.0, 0.3)),
                        along: Along::Angle,
                    };
                    let a = rate(&m.text(&[lid], 1.0), mesh, tool);
                    let said = said(&a);
                    let right = match said[..] {
                        [] => into < 0.0,
                        [(Severity::WillFail, w)] => into > 0.0 && w.contains("100%"),
                        _ => false,
                    };
                    if !right {
                        wrong.push(format!("D{d}, {mesh:?}, {lid:?}, {into}: {said:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}
