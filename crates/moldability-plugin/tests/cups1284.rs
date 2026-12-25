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
