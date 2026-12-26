//! Provenance: our own regression for the reviews of CamCraftLabs#1381 (for CamCraftLabs#1365): the foot
//! ring of an even cup with a rounded tip gives no MOLD-WALL-VAR, as the plugin reads it, nor does the
//! raised face of a flange as thick as its tube.

mod turned_step;

use mold::Settings;
use turned_step::{To, lines, turned_step};

/// The ranges of MOLD-WALL-VAR on `step`, upright and at 45 degrees, at 1 and 2 mm.
fn ranges(step: &str) -> Vec<(String, Vec<String>)> {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let mut out = Vec::new();
    for (pull, name) in [([0.0, 0.0, 1.0], "upright"), ([half, 0.0, half], "at 45")] {
        for spacing in [1.0, 2.0] {
            let s = Settings {
                material: "pp".into(),
                pull,
                spacing,
                ..Settings::default()
            };
            let c = moldability_plugin::check(step, &s, &["Cup".to_string()], &[]).expect("plugin");
            let found = (c.check.report.findings.iter())
                .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                .map(|f| f.why.measured.clone().unwrap_or_default())
                .collect();
            out.push((format!("{name}, {spacing} mm"), found));
        }
    }
    out
}

/// An even cup of radius `r`, `tall` mm tall over the underside of its floor, on a ring `wide` and `high`
/// whose tip is a half round, drawn whole or as two quarter rounds.
fn round_tipped([r, tall, wall]: [f64; 3], [wide, high]: [f64; 2], quarters: bool) -> String {
    let half = wide / 2.0;
    let (mid, level) = (r - half, half - high);
    let mut cup = lines(&[[6.0, 0.0], [r - wide, 0.0]]);
    cup.push(To::Round([r - wide, level], [mid, level]));
    if quarters {
        cup.push(To::Round([mid, -high], [mid, level]));
    }
    cup.extend(lines(&[
        [r, level],
        [r, tall],
        [r - wall, tall],
        [r - wall, wall],
        [6.0, wall],
    ]));
    turned_step(&cup)
}

#[test]
fn a_foot_ring_with_a_rounded_tip_is_no_wall() {
    for (cup, ring) in [
        ([40.0, 8.0, 2.0], [3.0, 1.8]),
        ([40.0, 15.0, 2.0], [3.0, 1.8]),
        ([20.0, 15.0, 1.5], [2.25, 1.35]),
        ([20.0, 25.0, 2.5], [3.75, 2.25]),
    ] {
        for quarters in [true, false] {
            for (run, found) in ranges(&round_tipped(cup, ring, quarters)) {
                assert!(
                    found.is_empty(),
                    "cup {cup:?}, ring {ring:?}, two quarter rounds {quarters}, {run}: {found:?}"
                );
            }
        }
    }
}

/// The flange is as thick as its tube. The air beside its raised face is open, but the face goes round the
/// bore of the tube: it is the section of an even cup on its ring, turned inside out.
#[test]
fn a_raised_face_on_an_even_flange_is_no_wall() {
    for (inner, wall, land) in [(10.0, 1.5, 3.0), (10.0, 2.0, 4.0), (15.0, 1.5, 3.0)] {
        let flange = turned_step(&lines(&[
            [inner, -1.0],
            [inner + land, -1.0],
            [inner + land, 0.0],
            [28.0, 0.0],
            [28.0, wall],
            [inner + wall, wall],
            [inner + wall, 30.0],
            [inner, 30.0],
        ]));
        for (run, found) in ranges(&flange) {
            assert!(
                found.is_empty(),
                "bore {inner}, tube of {wall}, {run}: {found:?}"
            );
        }
    }
}
