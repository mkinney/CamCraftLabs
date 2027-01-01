//! Plain stepped holes (CamCraftLabs#1617): the rim of the wider step bulges away from the axis, so
//! a drill of the smaller size is free and the hole is judged; a lip over the hole stops it.
//! Provenance: our own parts; the right answer comes from their numbers.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::turned::bored;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];

/// A through hole of the radius `low`, and of `high` from 15 mm to the top at 20 mm.
fn rate(low: f64, high: f64, mesh: Option<f64>) -> Analysis {
    let text = bored(20.0, &[(high, 20.0), (high, 15.0), (low, 15.0), (low, 0.0)]);
    let b = match mesh {
        None => step::read(&text),
        Some(within) => step::read_within(&text, within),
    };
    analyze("part", &b.expect("the part"), &Settings::default()).expect("an analysis")
}

/// How often the way of a drill is in doubt, and how many walls of holes "will fail".
fn said(a: &Analysis) -> (usize, usize) {
    let all = || a.report.findings.iter();
    let wall = |f: &&findings::Finding| {
        f.rule_id == "MACH-UNDERCUT"
            && f.severity == findings::Severity::WillFail
            && f.what.contains("cylinder face")
    };
    let not = all().filter(|f| f.rule_id == "MACH-NOT-JUDGED").count();
    (not, all().filter(wall).count())
}

/// The holes of the triage of #1624.
#[test]
fn a_reamed_mouth_is_judged() {
    for (drilled, reamed) in [(3.9, 4.0), (4.2, 4.3), (4.9, 5.0), (5.5, 5.6)] {
        let a = rate(drilled / 2.0, reamed / 2.0, None);
        assert_eq!(said(&a), (0, 0), "D{drilled} / D{reamed}");
    }
}

/// 80 steps of 0.3 to 8 % of the radius on D1.2 to D5.5, on both meshes, and each of them with the
/// smaller size on top: a lip over the hole.
#[test]
fn eighty_plain_steps_are_free_and_eighty_lips_are_not() {
    let mut wrong = Vec::new();
    for d in [1.2, 1.9, 2.5, 3.1, 3.7, 4.2, 4.5, 4.9, 5.3, 5.5] {
        for share in [0.003, 0.006, 0.01, 0.013, 0.017, 0.022, 0.04, 0.08] {
            let (low, high) = (d / 2.0, d / 2.0 * (1.0 + share));
            for mesh in MESHES {
                let free = said(&rate(low, high, mesh));
                if free != (0, 0) {
                    wrong.push(format!(
                        "step {free:?}: D{d}, {share} wider above, {mesh:?}"
                    ));
                }
                let lip = said(&rate(high, low, mesh));
                if lip != (0, 1) {
                    wrong.push(format!("lip {lip:?}: D{d}, a lip of {share}, {mesh:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}
