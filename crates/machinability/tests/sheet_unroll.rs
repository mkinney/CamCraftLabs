//! A part is called a bent sheet only when it unrolls to one flat piece (CamCraftLabs#1629): the
//! shelled boxes of the report, whose walls run into each other and into the floor, are rated as
//! milled parts; the notched box, a hat strip and the L, U and Z keep the advice; bends that close
//! a ring get none.
//! Provenance: our own parts (tools/solidcraft-parts/other-ways) and our own test strips.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/strips.rs"]
mod strips;

use common::data;
use findings::Finding;
use machinability::other_ways::{OtherWay, table};
use machinability::{Analysis, Settings, analyze};
use strips::{Bend, Flat, strip};

const AL: &str = "aluminum-6061";

fn rated(part: &str) -> Analysis {
    let s = Settings {
        material: AL.into(),
        ..Settings::default()
    };
    let b = machinability::reader::load(&data(&format!("{part}.brep.json"))).expect("load");
    analyze(part, &b, &s).expect("analyze")
}

fn sheet(a: &Analysis) -> Vec<&Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-SHEET-PART")
        .collect()
}

/// The bend allowance of one 90 degree bend of inside radius `r` in sheet `t`, at the neutral axis.
fn arc(r: f64, t: f64, k: f64) -> f64 {
    std::f64::consts::FRAC_PI_2 * (r + k * t)
}

/// The two shelled boxes of the report: their walls run into each other and into the floor, so
/// they are no flat piece to cut and bend; they are rated as milled parts.
#[test]
fn a_shelled_box_is_rated_as_a_milled_part() {
    for part in ["shelled_box", "shelled_box_thick"] {
        let a = rated(&format!("other-ways/{part}"));
        for rule in ["MACH-SHEET-PART", "MACH-SHEET-BEND", "MACH-SHEET-HOLE"] {
            assert!(
                a.report.findings.iter().all(|f| f.rule_id != rule),
                "{part}: {rule} fired"
            );
        }
        assert!(!a.verdict.contains("another way"), "{part}: {}", a.verdict);
        assert!(a.other_ways.iter().all(|w| w.id != "bend"), "{part}");
        // No finding and no advice says a word about a sheet.
        let words = a
            .report
            .findings
            .iter()
            .map(|f| format!("{} {}", f.what, f.why.text))
            .chain(a.other_ways.iter().map(OtherWay::text))
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        assert!(!words.contains("sheet"), "{part}: {words}");
        assert!(!words.contains("bent"), "{part}: {words}");
        // The score is not capped as a bent sheet part's is.
        assert!(a.score > 10.0, "{part}: score {}", a.score);
    }
}

/// The notched box of the report's third case: a box folded from sheet with the upright corners
/// notched open, so it unrolls to one flat piece and keeps the advice.
#[test]
fn a_box_with_notched_corners_is_bent_sheet() {
    let a = rated("other-ways/notched_box");
    let found = sheet(&a);
    assert_eq!(found.len(), 1, "{:?}", a.report.findings);
    assert!(found[0].what.contains("with 4 bends"), "{}", found[0].what);
    assert!(
        a.verdict
            .ends_with("; better made another way: cut and bent from sheet"),
        "{}",
        a.verdict
    );
    let bend = a
        .other_ways
        .iter()
        .find(|w| w.id == "bend")
        .expect("bend advice");
    // The blank: the floor between the tangent lines of the bends (the outside radius is 4 mm),
    // and each wall with its bend allowance, 0.445 of the thickness out from the inside of 2 mm.
    let k = table().expect("table").neutral_axis.k;
    let wall = arc(2.0, 2.0, k) + 26.0;
    let size = bend.size.expect("a size");
    let want = [2.0, 60.0 - 8.0 + 2.0 * wall, 80.0 - 8.0 + 2.0 * wall];
    for (got, want) in size.iter().zip(want) {
        assert!((got - want).abs() < 0.01, "{size:?}, by hand {want:?}");
    }
}

/// A top-hat stiffener is a strip of four bends: it keeps the bend advice and the flat size.
#[test]
fn a_hat_strip_keeps_the_bend_advice() {
    let hat = [
        Flat(10.0),
        Bend(90.0, 3.0),
        Flat(30.0),
        Bend(-90.0, 3.0),
        Flat(30.0),
        Bend(-90.0, 3.0),
        Flat(30.0),
        Bend(90.0, 3.0),
        Flat(10.0),
    ];
    let b = strip(&hat, 2.0, 40.0, false);
    let s = Settings {
        material: AL.into(),
        ..Settings::default()
    };
    let a = analyze("hat", &b, &s).expect("analyze");
    let bend = a
        .other_ways
        .iter()
        .find(|w| w.id == "bend")
        .expect("bend advice");
    let k = table().expect("table").neutral_axis.k;
    let want = 110.0 + 4.0 * arc(3.0, 2.0, k);
    let size = bend.size.expect("a size");
    assert!(
        (size[0] - 2.0).abs() < 0.01 && (size[1] - 40.0).abs() < 0.01,
        "{size:?}"
    );
    assert!((size[2] - want).abs() < 0.01, "{size:?}, by hand {want}");
    assert_eq!(sheet(&a).len(), 1);
}

/// The L, U and Z of the stored parts keep their advice and their sheet finding.
#[test]
fn the_l_u_and_z_keep_their_advice() {
    for part in [
        "l_bracket",
        "u_channel",
        "z_bracket",
        "two_way_bracket",
        "window_bracket",
    ] {
        let a = rated(&format!("other-ways/{part}"));
        assert_eq!(sheet(&a).len(), 1, "{part}");
        assert!(a.other_ways.iter().any(|w| w.id == "bend"), "{part}");
    }
}

/// Bends that close a ring are no flat piece: the square tube and a ring built here are no bent
/// sheet, and the closed ring of bends gets no advice at all.
#[test]
fn bends_that_close_a_ring_are_no_bent_sheet() {
    let a = rated("other-ways/square_tube");
    assert!(sheet(&a).is_empty(), "{:?}", a.report.findings);
    let q = Bend(90.0, 6.0);
    for (name, parts) in [
        (
            "frame",
            &[Flat(40.0), q, Flat(30.0), q, Flat(40.0), q, Flat(30.0), q][..],
        ),
        ("square tube", &[Flat(30.0), q].repeat(4)),
    ] {
        let b = strip(parts, 2.0, 40.0, true);
        let s = Settings {
            material: AL.into(),
            ..Settings::default()
        };
        let a = analyze("ring", &b, &s).expect("analyze");
        assert!(
            a.report
                .findings
                .iter()
                .all(|f| f.rule_id != "MACH-SHEET-PART"),
            "{name}: {:?}",
            a.report.findings
        );
        assert!(a.other_ways.iter().all(|w| w.id != "bend"), "{name}");
    }
}
