//! Provenance: our own regression for CamCraftLabs#1194: MOLD-WALL-VAR on a rim that stands on both
//! faces of a thinner plate and has thinner tips. The first wheel is that of the second review of
//! CamCraftLabs#1185.
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

/// What MOLD-WALL-VAR measures on `part`, over all pulls and both materials, at each spacing.
fn measured(part: &Brep, spacings: &[f64]) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for pull in [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]] {
        for material in ["pp", "abs"] {
            for &spacing in spacings {
                let s = Settings {
                    material: material.into(),
                    spacing,
                    pull,
                    ..Settings::default()
                };
                let c = mold::check("part", part, &s).expect("check");
                let found = (c.report.findings.iter())
                    .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                    .map(|f| f.why.measured.clone().unwrap_or_default())
                    .collect();
                out.push((format!("{pull:?} {material} at {spacing}"), found));
            }
        }
    }
    out
}

/// The runs without exactly one finding from 2 to 3 mm, within 0.015 mm.
fn not_two_to_three(name: &str, part: &Brep, spacings: &[f64]) -> Vec<String> {
    let near = |s: &str, want: f64| s.parse::<f64>().is_ok_and(|x| (x - want).abs() < 0.015);
    let right = |found: &str| {
        let range = found.split_once('(').and_then(|x| x.1.split_once(" mm"));
        let ends = range.and_then(|r| r.0.split_once(" to "));
        ends.is_some_and(|(lo, hi)| near(lo, 2.0) && near(hi, 3.0))
    };
    (measured(part, spacings).into_iter())
        .filter(|(_, found)| !(found.len() == 1 && right(&found[0])))
        .map(|(run, found)| format!("{name}, {run}: {found:?}"))
        .collect()
}

/// A web 2 mm thick with a rim 3 mm thick and 5 mm tall in all; each tip slopes on its inner side to
/// 2.25 mm.
const INNER: [[f64; 2]; 12] = [
    [6.0, 0.0],
    [17.0, 0.0],
    [17.0, -0.3],
    [17.75, -1.05],
    [17.75, -1.5],
    [20.0, -1.5],
    [20.0, 3.5],
    [17.75, 3.5],
    [17.75, 3.05],
    [17.0, 2.3],
    [17.0, 2.0],
    [6.0, 2.0],
];

#[test]
fn a_wheel_whose_rim_has_thinner_tips_is_found() {
    let bad = not_two_to_three("inner", &turned(&INNER, 48), &[2.0, 1.0]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_same_wheel_with_plain_tips_is_found() {
    let plain = [
        [6.0, 0.0],
        [17.0, 0.0],
        [17.0, -1.5],
        [20.0, -1.5],
        [20.0, 3.5],
        [17.0, 3.5],
        [17.0, 2.0],
        [6.0, 2.0],
    ];
    let bad = not_two_to_three("plain", &turned(&plain, 48), &[2.0, 1.0]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_wheel_whose_tips_slope_on_the_outer_side_is_found() {
    // At 2 mm: the facets of the rim are about as wide as its outer land is high, and the way across
    // the land is not the way across a facet.
    let outer = [
        [6.0, 0.0],
        [17.0, 0.0],
        [17.0, -1.5],
        [19.25, -1.5],
        [19.25, -1.05],
        [20.0, -0.3],
        [20.0, 2.3],
        [19.25, 3.05],
        [19.25, 3.5],
        [17.0, 3.5],
        [17.0, 2.0],
        [6.0, 2.0],
    ];
    let bad = not_two_to_three("outer", &turned(&outer, 48), &[2.0]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn low_rims_on_both_faces_of_a_thicker_plate_are_no_wall() {
    // A 3 mm plate with a rim 0.9 mm high on each face, 2 mm wide at its foot and 1.5 mm at its tip:
    // two low rims, as the one of CamCraftLabs#1183.
    let rims = [
        [6.0, 0.0],
        [16.0, 0.0],
        [16.0, -0.3],
        [16.5, -0.6],
        [16.5, -0.9],
        [18.0, -0.9],
        [18.0, 3.9],
        [16.5, 3.9],
        [16.5, 3.6],
        [16.0, 3.3],
        [16.0, 3.0],
        [6.0, 3.0],
    ];
    for (name, part) in [("ring", turned(&rims, 48)), ("plate", prism(&rims, 20.0))] {
        for (run, found) in measured(&part, &[2.0, 1.0]) {
            assert!(found.is_empty(), "{name}, {run}: {found:?}");
        }
    }
}
