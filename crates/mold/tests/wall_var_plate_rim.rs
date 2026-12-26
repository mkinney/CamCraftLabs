//! MOLD-WALL-VAR (CamCraftLabs#1322): a low rim on one face of a plate is a lip on the plate, not
//! a wall of the part: neither its width nor its height with the plate gives a finding, and the
//! plate under it is the wall. A rim that goes on through the plate as one wall -- the rim of a
//! wheel and the uneven rims of CamCraftLabs#1194 and #1213 -- is no such lip, and neither is the
//! short thick end of a plate (CamCraftLabs#1063): both keep their findings.
//! Provenance: our own test geometry.
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

/// The section of a ring on the plate from (4, 0) to (18, `t`): `wide` at its foot and `up` high
/// over the plate, `down` high under it; each half slopes on its inner side to a tip 0.8 times as
/// wide, as in the sweep of CamCraftLabs#1252.
fn rim(t: f64, wide: f64, up: f64, down: f64) -> Vec<[f64; 2]> {
    let (foot, tip) = (18.0 - wide, 18.0 - 0.8 * wide);
    let mut out = vec![[4.0, 0.0]];
    if down > 0.0 {
        out.extend([[foot, 0.0], [foot, -0.3 * down]]);
        out.extend([[tip, -0.7 * down], [tip, -down]]);
    }
    out.extend([[18.0, -down], [18.0, t + up]]);
    if up > 0.0 {
        out.extend([[tip, t + up], [tip, t + 0.7 * up]]);
        out.extend([[foot, t + 0.3 * up], [foot, t]]);
    }
    out.push([4.0, t]);
    out
}

/// The MOLD-WALL-VAR findings of a part as their measured texts.
fn findings(part: &Brep, pull: [f64; 3], spacing: f64) -> Vec<String> {
    let s = Settings {
        material: "pp".into(),
        spacing,
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// The two examples of CamCraftLabs#1322: a plate 1.5 mm with a rim 1.8 mm wide and 0.72 mm high,
/// 48 steps, pull x, 1 mm, gave 1.44 to 2.22 mm, the plate and the rim; a plate 2 mm with a rim
/// 2.4 mm wide and 1.2 mm high, straight, 0.7 mm, gave 2.00 to 2.40 mm. Neither is a wall.
#[test]
fn the_examples_of_1322() {
    let part = turned(&rim(1.5, 1.8, 0.72, 0.0), 48);
    let found = findings(&part, [1.0, 0.0, 0.0], 1.0);
    assert!(found.is_empty(), "{found:?}");
    let part = prism(&rim(2.0, 2.4, 1.2, 0.0), 20.0);
    let found = findings(&part, [1.0, 0.0, 0.0], 0.7);
    assert!(found.is_empty(), "{found:?}");
}

/// A low rim on one face of a plate gives no finding at any of the widths, heights, pulls,
/// spacings and steps of the sweep of CamCraftLabs#1252 that these stand for: the width of the
/// rim is a lip on the plate, and the height of the rim with the plate is the plate's own (the
/// ruling of CamCraftLabs#1183 completed by CamCraftLabs#1322).
#[test]
fn low_rims_give_no_finding() {
    // (plate, width over the plate, height over its width), as in the sweep.
    let cases = [
        (1.5, 1.7, 0.4),
        (1.5, 1.3, 0.75),
        (2.0, 1.7, 0.75),
        (2.5, 1.5, 0.5),
    ];
    for (t, k, h) in cases {
        let outline = rim(t, k * t, h * k * t, 0.0);
        for (how, part) in [
            ("straight", prism(&outline, 20.0)),
            ("96 steps", turned(&outline, 96)),
        ] {
            for (pull, way) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
                for spacing in [1.0, 0.7] {
                    let found = findings(&part, way, spacing);
                    assert!(
                        found.is_empty(),
                        "low {t} {k} {h}, {how}, pull {pull}, {spacing}: {found:?}"
                    );
                }
            }
        }
    }
}

/// The rim of a wheel goes on through the plate as one wall (CamCraftLabs#1194, #1213): it keeps
/// its finding, as the sweep of CamCraftLabs#1252 has it at every pull and spacing.
#[test]
fn the_rim_of_a_wheel_keeps_its_finding() {
    let part = turned(&rim(2.0, 3.4, 1.36, 1.36), 96);
    for (pull, way) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
        let found = findings(&part, way, 1.0);
        assert_eq!(found.len(), 1, "pull {pull}: {found:?}");
        assert!(
            found[0].contains("2.00 to 3.40 mm"),
            "pull {pull}: {found:?}"
        );
    }
}

/// The uneven rims of CamCraftLabs#1194 go on through the plate as one wall and keep their
/// finding, as the sweep of CamCraftLabs#1252 has it.
#[test]
fn the_uneven_rims_keep_their_finding() {
    let part = prism(&rim(2.0, 2.4, 1.8, 0.96), 20.0);
    let found = findings(&part, [1.0, 0.0, 0.0], 1.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("2.00 to 2.40 mm"), "{found:?}");
}

/// The short thick end of a plate is no lip on the plate (CamCraftLabs#1063): it keeps its
/// finding, though the part has no rim whose width is left out.
#[test]
fn the_thick_end_keeps_its_finding() {
    #[path = "support/plate.rs"]
    mod support;
    use support::{measured, plate};
    let top = [[0.0, 2.0], [8.0, 2.0], [8.0, 3.0], [10.85, 3.0]];
    let found = measured(&plate(&top, (-5.0, 5.0)), "pp", 1.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("2.00 to 3.00 mm"), "{found:?}");
}
