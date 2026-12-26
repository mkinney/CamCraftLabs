//! Provenance: our own regression for CamCraftLabs#1284: the cups of the issue on the fine mesh of
//! the mold crate — wall and floor of one thickness, the ring twice as wide as the wall and 0.4 of
//! that high, plain or with sloped sides, inner fillet none, half and the whole wall — give no
//! MOLD-WALL-VAR at the three pulls of the issue and at 1 and 2 mm. The plugin reads the same cups
//! of the STEP export in `crates/moldability-plugin/tests/cups1284.rs`; the ring of an even cup is
//! the width of the ring, not a wall of the part, on either mesh.
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

/// The cup of wall `wall`: the ring twice as wide as the wall and 0.4 of that high, plain or with
/// sides sloping in by 0.12 of the ring's width, and the inner fillet `f` times the wall drawn as
/// a quarter round of 6 steps.
fn cup(wall: f64, f: f64, sloped: bool) -> Brep {
    let wide = 2.0 * wall;
    let fillet = f * wall;
    let high = 0.4 * wide;
    let inner = 20.0 - wide;
    let side = 20.0 - wall;
    let mut pts: Vec<[f64; 2]> = vec![[6.0, 0.0], [inner, 0.0]];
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
    pts.extend_from_slice(&[[20.0, 15.0], [side, 15.0]]);
    if fillet > 0.0 {
        let up = wall + fillet;
        for k in 1..=6 {
            let a = std::f64::consts::FRAC_PI_2 * (k as f64) / 6.0;
            pts.push([side - fillet + fillet * a.cos(), up - fillet * a.sin()]);
        }
        pts.push([6.0, wall]);
    } else {
        pts.extend_from_slice(&[[side, wall], [6.0, wall]]);
    }
    turned(&pts, 48)
}

#[test]
fn the_even_cups_give_no_wall_variance_on_the_fine_mesh() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let pulls = [[0.0, 0.0, 1.0], [0.34202, 0.0, 0.93969], [half, 0.0, half]];
    let mut bad = Vec::new();
    for wall in [1.5, 2.0, 2.5] {
        for f in [0.0, 0.5, 1.0] {
            for &sloped in &[false, true] {
                let part = cup(wall, f, sloped);
                for pull in pulls {
                    for spacing in [1.0, 2.0] {
                        let s = Settings {
                            material: "pp".into(),
                            spacing,
                            pull,
                            ..Settings::default()
                        };
                        let c = mold::check("part", &part, &s).expect("check");
                        let found: Vec<_> = c
                            .report
                            .findings
                            .iter()
                            .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                            .map(|f| f.why.measured.clone().unwrap_or_default())
                            .collect();
                        if !found.is_empty() {
                            bad.push(format!(
                                "wall {wall}, fillet {f}x, {sloped}, {pull:?} at {spacing}: {found:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// At each pull and spacing the prism of `outline` gives one MOLD-WALL-VAR, whose range has `range`.
fn assert_found(what: &str, outline: &[[f64; 2]], range: &str) {
    let part = prism(outline, 40.0);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for pull in [[0.0, 0.0, 1.0], [0.34202, 0.0, 0.93969], [half, 0.0, half]] {
        for spacing in [1.0, 2.0] {
            let s = Settings {
                spacing,
                pull,
                ..Settings::default()
            };
            let c = mold::check("part", &part, &s).expect("check");
            let found: Vec<_> = (c.report.findings.iter())
                .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                .map(|f| f.why.measured.clone().unwrap_or_default())
                .collect();
            assert!(
                found.len() == 1 && found[0].contains(range),
                "{what}, {pull:?} at {spacing}: {found:?}"
            );
        }
    }
}

/// The base of a narrow channel (a card guide) with side flanges a little above it is no foot ring
/// either, though it is less than 3 times as wide as a wall and the flanges are as thick as the walls:
/// two walls stand on it.
#[test]
fn the_thick_base_of_a_narrow_flanged_channel_keeps_its_finding() {
    let outline = [
        [-3.7, 0.0],
        [3.7, 0.0],
        [3.7, 1.0],
        [13.7, 1.0],
        [13.7, 3.5],
        [3.7, 3.5],
        [3.7, 12.0],
        [1.2, 12.0],
        [1.2, 3.125],
        [-1.2, 3.125],
        [-1.2, 12.0],
        [-3.7, 12.0],
        [-3.7, 3.5],
        [-13.7, 3.5],
        [-13.7, 1.0],
        [-3.7, 1.0],
    ];
    assert_found("card guide", &outline, "2.50 to 3.13 mm");
}

/// The base of a deep channel with side flanges a little above it is no foot ring: it is 16 mm wide
/// under walls of 1.5 mm, and twice as thick as they are.
#[test]
fn the_thick_base_of_a_flanged_channel_keeps_its_finding() {
    for up in [1.0, 5.0] {
        let outline = [
            [-8.0, 0.0],
            [8.0, 0.0],
            [8.0, up],
            [16.0, up],
            [16.0, up + 1.5],
            [8.0, up + 1.5],
            [8.0, 25.0],
            [6.5, 25.0],
            [6.5, 3.0],
            [-6.5, 3.0],
            [-6.5, 25.0],
            [-8.0, 25.0],
            [-8.0, up + 1.5],
            [-16.0, up + 1.5],
            [-16.0, up],
            [-8.0, up],
        ];
        assert_found(&format!("flanges {up} up"), &outline, "to 3.00 mm");
    }
}
