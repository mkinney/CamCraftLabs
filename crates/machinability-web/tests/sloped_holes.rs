//! An upright hole that starts on a slope is drilled from the top, however coarse the mesh of its
//! rim is there (CamCraftLabs#1617), and a bar over such a rim still stops the drill. A rim so coarse
//! that nothing can be said is named as not judged.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::sloped::{Along, sloped};

const SIZES: [f64; 4] = [1.0, 2.54, 5.0, 5.9];

fn rate(text: &str, mesh: Option<f64>) -> Analysis {
    let b = match mesh {
        None => step::read(text),
        Some(within) => step::read_within(text, within),
    };
    analyze("part", &b.expect("a part"), &Settings::default()).expect("an analysis")
}

/// What is said about the reach of the round walls, with how bad it is.
fn walls(a: &Analysis) -> Vec<(Severity, &str)> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == "MACH-UNDERCUT" && f.what.contains("cylinder face"))
        .map(|f| (f.severity, f.what.as_str()))
        .collect()
}

/// Nothing is over the hole, so a drill of its size comes down to its end from the top.
fn all_drilled(along: Along, mesh: Option<f64>) {
    let mut wrong = Vec::new();
    for d in SIZES {
        for slope in 55..=80 {
            let a = rate(&sloped(d / 2.0, f64::from(slope), along, None), mesh);
            let of_reach = a.report.findings.iter();
            let said: Vec<&str> = of_reach
                .filter(|f| f.rule_id == "MACH-UNDERCUT")
                .map(|f| f.what.as_str())
                .collect();
            if !said.is_empty() {
                wrong.push(format!("D{d}, {slope} degrees: {said:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

#[test]
fn a_rim_split_by_its_length_leaves_the_drill_its_way() {
    all_drilled(Along::Length, None);
}

#[test]
fn a_rim_split_by_the_angle_leaves_the_drill_its_way() {
    all_drilled(Along::Angle, None);
}

#[test]
fn a_fine_mesh_of_the_rim_leaves_the_drill_its_way() {
    all_drilled(Along::Length, Some(5e-3));
    all_drilled(Along::Angle, Some(5e-3));
}

/// A bar 1 x 1 over the high side of the slope that reaches 0.01 mm into the circle of the drill, in
/// the band where the flats of the coarse rim lie: the wall under it is out of reach.
#[test]
fn a_bar_over_a_coarse_rim_still_stops_the_drill() {
    let mut wrong = Vec::new();
    for d in SIZES {
        for slope in [55.0, 65.0, 70.0, 80.0] {
            for along in [Along::Length, Along::Angle] {
                let from = 15.0 + d / 2.0 - 0.01;
                let z = 12.0 + (from + 1.0) * f64::to_radians(slope).tan();
                let bar = ([from, 14.5, z], [from + 1.0, 15.5, z + 1.0]);
                let a = rate(&sloped(d / 2.0, slope, along, Some(bar)), None);
                let said = walls(&a);
                if !matches!(said[..], [(Severity::WillFail, w)] if w.contains("100%")) {
                    wrong.push(format!("D{d}, {slope}, {along:?}: {said:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}
