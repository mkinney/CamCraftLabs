//! MOLD-WALL-VAR (CamCraftLabs#1170): a wall that halves over a taper keeps its finding. The nominal
//! wall of the rule leaves out the taper (CamCraftLabs#1068) and is lower than the one MOLD-THICK
//! takes; with a limit from the lower one, the thick half was in neither rule.
//! Provenance: our own test geometry, with the sizes of CamCraftLabs#1170 and its comment; it gives
//! no radii for the disc from 4 to 2 mm, which are our own.
mod tapered_parts;

use machinability::brep::Brep;
use mold::Settings;
use tapered_parts::{disc, plate, tube};

/// The part has one MOLD-WALL-VAR finding, from `thin` to `thick`.
fn varies(name: &str, part: &Brep, [thick, thin]: [f64; 2]) {
    let s = Settings {
        material: "pp".into(),
        spacing: 1.0,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let found: Vec<String> = (c.report.findings.iter())
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect();
    let range = format!("({thin:.2} to {thick:.2} mm");
    assert!(
        found.len() == 1 && found[0].contains(&range),
        "{name}: {found:?}, want {range:?}"
    );
}

#[test]
fn a_disc_from_6_to_3_mm_varies() {
    for taper in [2.5, 3.1, 3.3, 3.6] {
        let part = disc([40.0, 20.0], [6.0, 3.0], taper);
        varies(&format!("{taper} : 1"), &part, [6.0, 3.0]);
    }
}

#[test]
fn a_smaller_disc_from_6_to_3_mm_varies() {
    varies("3.8 : 1", &disc([35.0, 15.0], [6.0, 3.0], 3.8), [6.0, 3.0]);
}

#[test]
fn a_disc_from_4_to_2_mm_varies() {
    for taper in [3.1, 3.3, 3.6] {
        let part = disc([40.0, 22.0], [4.0, 2.0], taper);
        varies(&format!("{taper} : 1"), &part, [4.0, 2.0]);
    }
}

#[test]
fn a_disc_from_5_to_2_5_mm_varies() {
    for taper in [3.3, 3.6, 3.8] {
        let part = disc([25.0, 10.0], [5.0, 2.5], taper);
        varies(&format!("{taper} : 1"), &part, [5.0, 2.5]);
    }
}

#[test]
fn a_tube_whose_wall_halves_over_a_taper_varies() {
    let part = tube(12.0, [4.0, 2.0], 3.6, [15.0, 15.0]);
    varies("4 to 2 mm", &part, [4.0, 2.0]);
    // The flats of the round faces do not lie quite opposite each other: 6.01 mm.
    let part = tube(20.0, [6.0, 3.0], 3.3, [20.0, 20.0]);
    varies("6 to 3 mm", &part, [6.01, 3.0]);
}

#[test]
fn a_plate_whose_wall_halves_over_a_ramp_varies() {
    // The ramp is in the middle: the median of all wall measures is on it, that of the parallel ones
    // is the thin half.
    for walls in [[4.0, 2.0], [6.0, 3.0]] {
        let part = plate([80.0, 50.0], walls, 1.0, 40.0);
        varies(&format!("plate {walls:?}"), &part, walls);
    }
}
