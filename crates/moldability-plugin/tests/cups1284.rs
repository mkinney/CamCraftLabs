//! Provenance: our own regression for CamCraftLabs#1284: the cups of the issue — radius 20, 15 mm
//! tall, wall and floor of one thickness (1.5, 2, 2.5 mm), ring 1.5, 1.7 and 2 times as wide as
//! the wall and 0.4 times as high as it is wide, plain or with sloped sides, inner fillet none,
//! half and the whole wall — give no MOLD-WALL-VAR at the three pulls of the issue and at 1 and
//! 2 mm, as the plugin reads them. Before the fix 29 of the 54 gave a finding at one pull or
//! another; the ring of an even cup is the width of the ring, not a wall of the part.

mod turned_step;

use mold::Settings;
use turned_step::{To, lines, turned_step};

/// The cup of wall `wall`: the ring `k` times as wide as the wall and 0.4 of that high, plain or
/// with sides sloping in by 0.12 of the ring's width, and the inner fillet `f` times the wall.
fn cup(wall: f64, k: f64, f: f64, sloped: bool) -> String {
    let wide = k * wall;
    let fillet = f * wall;
    let high = 0.4 * wide;
    let inner = 20.0 - wide;
    let side = 20.0 - wall;
    let mut pts = vec![[6.0, 0.0], [inner, 0.0]];
    if sloped {
        let slope = 0.12 * wide;
        pts.extend_from_slice(&[
            [inner, -0.4 * high],
            [inner + slope, -0.7 * high],
            [inner + slope, -high],
            [20.0 - slope, -high],
            [20.0 - slope, -0.7 * high],
            [20.0, -0.4 * high],
        ]);
    } else {
        pts.extend_from_slice(&[[inner, -high], [20.0, -high]]);
    }
    let mut cup = lines(&pts);
    cup.push(To::Line([20.0, 15.0]));
    cup.push(To::Line([side, 15.0]));
    if fillet > 0.0 {
        let up = wall + fillet;
        cup.push(To::Hollow([side, up], [side - fillet, up]));
        cup.extend(lines(&[[side - fillet, wall], [6.0, wall]]));
    } else {
        cup.push(To::Line([side, wall]));
        cup.push(To::Line([6.0, wall]));
    }
    turned_step(&cup)
}

/// The MOLD-WALL-VAR findings of the 54 cups at one pull, each as its own text.
fn findings(pull: [f64; 3]) -> Vec<String> {
    let mut out = Vec::new();
    for wall in [1.5, 2.0, 2.5] {
        for k in [1.5, 1.7, 2.0] {
            for f in [0.0, 0.5, 1.0] {
                for &sloped in &[false, true] {
                    let step = cup(wall, k, f, sloped);
                    for spacing in [1.0, 2.0] {
                        let s = Settings {
                            pull,
                            spacing,
                            ..Settings::default()
                        };
                        let c = moldability_plugin::check(&step, &s, &["Cup".to_string()], &[])
                            .expect("plugin");
                        for finding in c
                            .check
                            .report
                            .findings
                            .iter()
                            .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                        {
                            out.push(format!(
                                "wall {wall}, ring {k}x, fillet {f}x, {sloped}, at {spacing}: {finding:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    out
}

#[test]
fn the_even_cups_give_no_wall_variance_upright() {
    let bad = findings([0.0, 0.0, 1.0]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_even_cups_give_no_wall_variance_at_20_degrees() {
    let bad = findings([0.34202, 0.0, 0.93969]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_even_cups_give_no_wall_variance_at_45_degrees() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let bad = findings([half, 0.0, half]);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The measured ranges of MOLD-WALL-VAR on the part turned from `outline`, upright and at 45 degrees.
fn ranges(outline: &[[f64; 2]], spacing: f64) -> Vec<Vec<String>> {
    let step = turned_step(&lines(outline));
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let at = |pull| {
        let s = Settings {
            pull,
            spacing,
            ..Settings::default()
        };
        let c = moldability_plugin::check(&step, &s, &["Cup".to_string()], &[]).expect("plugin");
        let found = c.check.report.findings.iter();
        found
            .filter(|f| f.rule_id == "MOLD-WALL-VAR")
            .map(|f| f.why.measured.clone().unwrap_or_default())
            .collect()
    };
    vec![at([0.0, 0.0, 1.0]), at([half, 0.0, half])]
}

/// Each pull gives one finding, whose range ends at `thick`, the thickness of the pad or the floor.
fn assert_found(what: &str, outline: &[[f64; 2]], spacing: f64, thick: &str) {
    let all = ranges(outline, spacing);
    let to = format!("to {thick} mm");
    assert!(
        all.iter().all(|f| f.len() == 1 && f[0].contains(&to)),
        "{what} at {spacing}: {all:?}"
    );
}

/// A pad under the middle of the floor is no foot ring: the wall of the cup does not stand over it.
#[test]
fn a_thick_pad_away_from_the_wall_keeps_its_finding() {
    for (high, spacing, thick) in [(1.5, 1.0, "3.00"), (2.0, 2.0, "3.50")] {
        let pad = [
            [3.0, -high],
            [12.0, -high],
            [12.0, 0.0],
            [20.0, 0.0],
            [20.0, 15.0],
            [18.5, 15.0],
            [18.5, 1.5],
            [3.0, 1.5],
        ];
        assert_found(&format!("pad {high} high"), &pad, spacing, thick);
    }
}

/// Nor is the underside of a thick floor beside a groove.
#[test]
fn a_thick_floor_with_a_groove_keeps_its_finding() {
    for (tall, spacing) in [(15.0, 1.0), (25.0, 1.0), (25.0, 2.0)] {
        let floor = [
            [3.0, 0.0],
            [12.0, 0.0],
            [12.0, 0.5],
            [13.0, 0.5],
            [13.0, 0.0],
            [20.0, 0.0],
            [20.0, tall],
            [18.5, tall],
            [18.5, 3.0],
            [3.0, 3.0],
        ];
        assert_found(
            &format!("floor of a cup {tall} tall"),
            &floor,
            spacing,
            "3.00",
        );
    }
}

/// Nor is it when the groove is so near the middle that the wall does begin over the land: the land is
/// then 11 to 13 mm wide under a wall of 1.5 mm.
#[test]
fn a_thick_floor_with_a_groove_near_the_middle_keeps_its_finding() {
    for (at, deep, tall) in [(6.0, 0.3, 25.0), (8.0, 0.5, 25.0), (8.0, 0.5, 40.0)] {
        let floor = [
            [3.0, 0.0],
            [at, 0.0],
            [at, deep],
            [at + 1.0, deep],
            [at + 1.0, 0.0],
            [20.0, 0.0],
            [20.0, tall],
            [18.5, tall],
            [18.5, 3.0],
            [3.0, 3.0],
        ];
        for spacing in [1.0, 2.0] {
            let what = format!("groove at {at}, cup {tall} tall");
            assert_found(&what, &floor, spacing, "3.00");
        }
    }
}

/// Nor is the floor round a recess in the middle of the underside.
#[test]
fn a_thick_floor_with_a_recessed_underside_keeps_its_finding() {
    let floor = [
        [3.0, 1.0],
        [8.0, 1.0],
        [8.0, 0.0],
        [20.0, 0.0],
        [20.0, 15.0],
        [18.5, 15.0],
        [18.5, 2.5],
        [3.0, 2.5],
    ];
    for spacing in [1.0, 2.0] {
        assert_found("recessed underside", &floor, spacing, "2.50");
    }
}

/// The raised face of a tube flange is no foot ring of an even cup: the flange is thicker than the
/// tube, and that is the finding.
#[test]
fn a_raised_face_on_a_thick_flange_keeps_its_finding() {
    for wide in [4.0, 5.0] {
        let flange = [
            [10.0, -1.0],
            [10.0 + wide, -1.0],
            [10.0 + wide, 0.0],
            [28.0, 0.0],
            [28.0, 3.0],
            [12.0, 3.0],
            [12.0, 30.0],
            [10.0, 30.0],
        ];
        for spacing in [1.0, 2.0] {
            let all = ranges(&flange, spacing);
            assert!(
                all.iter().all(|f| f.len() == 1),
                "raised face {wide} wide at {spacing}: {all:?}"
            );
        }
    }
}
