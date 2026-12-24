//! Provenance: our own regression for CamCraftLabs#1183: MOLD-WALL-VAR on a low rim whose tip is
//! thinner than its foot, and on a wall that widens on both sides towards its edge. The sizes are
//! those of the review of CamCraftLabs#1179.
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

/// The thickness range that a finding writes, as in "variation 33.5 % (2.00 to 3.00 mm, ...".
fn range(found: &str) -> Option<(f64, f64)> {
    let (lo, rest) = found.split_once('(')?.1.split_once(" to ")?;
    Some((lo.parse().ok()?, rest.split_once(" mm")?.0.parse().ok()?))
}

/// The runs, over all pulls and both materials, whose MOLD-WALL-VAR findings are not `want`: none,
/// or one with that range within 0.03 mm (a ray from the end of a taper is a little longer than the
/// edge behind it is thick).
fn wrong(name: &str, part: &Brep, want: Option<(f64, f64)>, spacings: &[f64]) -> Vec<String> {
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
                let found: Vec<String> = (c.report.findings.iter())
                    .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                    .map(|f| f.why.measured.clone().unwrap_or_default())
                    .collect();
                let right = match want {
                    None => found.is_empty(),
                    Some((lo, hi)) => {
                        found.len() == 1
                            && range(&found[0])
                                .is_some_and(|r| (r.0 - lo).abs() < 0.03 && (r.1 - hi).abs() < 0.03)
                    }
                };
                if !right {
                    out.push(format!(
                        "{name}, {pull:?} {material} at {spacing}: {found:?}"
                    ));
                }
            }
        }
    }
    out
}

/// A 3 mm ring with a rim 0.9 mm high whose foot is 2 mm wide and whose tip is 1.5 mm wide.
const RIM: [[f64; 2]; 8] = [
    [6.0, 0.0],
    [18.0, 0.0],
    [18.0, 3.9],
    [16.5, 3.9],
    [16.5, 3.6],
    [16.0, 3.3],
    [16.0, 3.0],
    [6.0, 3.0],
];

#[test]
fn the_width_of_a_low_rim_with_a_thinner_tip_is_no_wall() {
    let spacings = [2.0, 1.0, 0.5, 0.25];
    let bad = wrong("ring", &turned(&RIM, 48), None, &spacings);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_width_of_a_low_rim_that_slopes_on_any_side_is_no_wall() {
    // A 4 mm plate with a rim 0.9 mm high, 2.5 mm wide at its foot: the slope inside, outside, and on
    // both sides.
    let inside = [[6.0, 4.0], [6.0, 4.3], [7.0, 4.6], [7.0, 4.9], [8.5, 4.9]];
    let outside = [[6.0, 4.0], [6.0, 4.9], [7.5, 4.9], [7.5, 4.6], [8.5, 4.3]];
    let both = [
        [6.0, 4.0],
        [6.0, 4.3],
        [6.5, 4.6],
        [6.5, 4.9],
        [8.0, 4.9],
        [8.0, 4.6],
        [8.5, 4.3],
    ];
    let mut bad = Vec::new();
    for (name, rim) in [
        ("inside", &inside[..]),
        ("outside", &outside[..]),
        ("both", &both[..]),
    ] {
        let mut profile = vec![[0.0, 0.0], [8.5, 0.0]];
        profile.extend(rim.iter().rev());
        profile.push([0.0, 4.0]);
        bad.extend(wrong(name, &prism(&profile, 20.0), None, &[2.0, 1.0]));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_thick_edge_behind_a_taper_on_both_sides_is_found() {
    // A 1.5 mm wall that widens evenly on both sides over 3.6 mm to an edge 2.4 mm thick.
    let half = [[0.0, 0.75], [10.0, 0.75], [13.6, 1.2], [14.56, 1.2]];
    let mut profile: Vec<[f64; 2]> = half.iter().map(|p| [p[0], -p[1]]).collect();
    profile.extend(half.iter().rev());
    let part = prism(&profile, 20.0);
    let bad = wrong(
        "both sides",
        &part,
        Some((1.5, 2.4)),
        &[2.0, 1.0, 0.5, 0.25],
    );
    assert!(bad.is_empty(), "{bad:#?}");
}
