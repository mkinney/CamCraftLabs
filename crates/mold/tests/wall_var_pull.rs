//! Provenance: our own regression for CamCraftLabs#1177: MOLD-WALL-VAR on walls that stand along the
//! pull, with their thick edge behind a taper along the pull too.
#[path = "support/plate.rs"]
mod support;
use mold::Settings;
use support::{measured, plate};

/// The measured texts of the MOLD-WALL-VAR findings of a plate 20 mm along Y with the pull along Y.
fn along(top: &[[f64; 2]], material: &str, spacing: f64) -> Vec<String> {
    let s = Settings {
        material: material.into(),
        spacing,
        pull: [0.0, 1.0, 0.0],
        ..Settings::default()
    };
    let c = mold::check("part", &plate(top, (0.0, 20.0)), &s).expect("check");
    let found = c.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

#[test]
fn a_thick_edge_behind_a_taper_along_the_pull_is_found_at_any_spacing() {
    let plain = vec![[0.0, 2.0], [10.0, 2.0], [11.6, 2.8], [13.0, 2.8]];
    let mut wrong = Vec::new();
    for material in ["pp", "abs"] {
        for spacing in [2.0, 1.0, 0.5, 0.25] {
            // The same edge gives the same answer with the pull across the wall.
            let across = measured(&plate(&plain, (0.0, 20.0)), material, spacing);
            for (pull, found) in [("y", along(&plain, material, spacing)), ("z", across)] {
                if found.len() != 1 || !found[0].contains("(2.00 to 2.80 mm") {
                    wrong.push(format!("pull {pull}, {material} at {spacing}: {found:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_width_of_a_low_rim_along_the_pull_is_no_wall() {
    // A 2 mm plate with a rim 0.2 mm high, its side straight or sloped, and with a rib.
    let straight = vec![[0.0, 2.0], [10.0, 2.0], [10.0, 2.2], [11.6, 2.2]];
    let sloped = vec![[0.0, 2.0], [10.0, 2.0], [10.2, 2.2], [11.6, 2.2]];
    let mut rib = sloped.clone();
    rib.extend([[11.8, 2.0], [21.8, 2.0]]);
    let mut wrong = Vec::new();
    for top in [straight, sloped, rib] {
        for spacing in [2.0, 1.0, 0.5] {
            let found = along(&top, "pp", spacing);
            if !found.is_empty() {
                wrong.push(format!("{top:?} at {spacing}: {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
