//! Provenance: our own regression for CamCraftLabs#1230: MOLD-WALL-VAR on the cup of CamCraftLabs#1203
//! as SolidCraft exports it and the plugin reads it. The plugin's STEP reader meshes a round face of
//! this cup at about 30 steps, coarser than the 48 to 128 steps of the mold tests, and the width of
//! the cup's low foot ring was still a finding (1.42 to 2.02 mm on a 1.5 mm wall). The wheel of
//! CamCraftLabs#1194 keeps its finding on the same path. The parts are the SolidCraft exports of
//! tools/mold-parts/cup1203.json and wheel1194.json, stored as data/mold/solidcraft/<name>.step by
//! make.sh; the STEP is the gate. The plain wheels are those of the review of CamCraftLabs#1268.

mod turned_step;

use mold::Settings;
use turned_step::{To, lines, turned_step};

/// The STEP export of the SolidCraft script `<name>` of tools/mold-parts.
fn export(name: &str) -> String {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The MOLD-WALL-VAR findings of `step`, as their measured texts, at each pull and spacing. The
/// pulls are the upright one and two at an angle (20 and 45 degrees off it, in XZ), as the review
/// of CamCraftLabs#1230 checked.
fn walls(step: &str, body: &str, spacings: &[f64]) -> Vec<(String, Vec<String>)> {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let mut out = Vec::new();
    for pull in [[0.0, 0.0, 1.0], [0.34202, 0.0, 0.93969], [half, 0.0, half]] {
        for &spacing in spacings {
            let s = Settings {
                pull,
                spacing,
                ..Settings::default()
            };
            let c = moldability_plugin::check(step, &s, &[body.to_string()], &[]).expect("plugin");
            let found = c
                .check
                .report
                .findings
                .iter()
                .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                .map(|f| f.why.measured.clone().unwrap_or_default())
                .collect();
            out.push((format!("{pull:?} at {spacing}"), found));
        }
    }
    out
}

/// The range a finding writes, as in "variation 54.2 % (2.00 to 3.08 mm, ...".
fn range(found: &str) -> (f64, f64) {
    let read = || {
        let (lo, rest) = found.split_once('(')?.1.split_once(" to ")?;
        Some((lo.parse().ok()?, rest.split_once(" mm")?.0.parse().ok()?))
    };
    read().expect("a range in the finding")
}

#[test]
fn the_cup_of_1203_gives_no_wall_variance_in_the_plugin() {
    // The cup of CamCraftLabs#1203: wall and floor 1.5 mm, the ring 2.55 mm wide at the floor and
    // 1 mm high. No wall of one thickness, so no finding at any pull or spacing.
    let step = export("cup1203");
    for (run, found) in walls(&step, "Cup", &[1.0, 2.0]) {
        assert!(found.is_empty(), "cup1203, {run}: {found:?}");
    }
}

#[test]
fn the_wheel_of_1194_keeps_its_wall_variance_in_the_plugin() {
    // The wheel of CamCraftLabs#1194: a web of 2 mm and a rim of 3 mm. Its finding is the wheel
    // that is found today and must not be lost by the fix of CamCraftLabs#1230. At the plugin's
    // default spacing the finding is 2.00 to 3.06..3.08 mm on this mesh; at 2 mm the STEP mesh
    // gives none already before the fix, so the default spacing is the one checked here.
    let step = export("wheel1194");
    for (run, found) in walls(&step, "Wheel", &[1.0]) {
        let one: Vec<_> = found.iter().map(|f| range(f)).collect();
        assert_eq!(one.len(), 1, "wheel1194, {run}: {found:?}");
        let (lo, hi) = one[0];
        assert!(
            (lo - 2.0).abs() < 0.015 && (hi - 3.0).abs() < 0.1,
            "wheel1194, {run}: {found:?}"
        );
    }
}

/// A wheel of radius 20: its web, and a rim `wide` that stands `out` on both faces of the web.
fn wheel(web: f64, wide: f64, out: f64) -> String {
    let inner = 20.0 - wide;
    turned_step(&lines(&[
        [6.0, 0.0],
        [inner, 0.0],
        [inner, -out],
        [20.0, -out],
        [20.0, web + out],
        [inner, web + out],
        [inner, web],
        [6.0, web],
    ]))
}

#[test]
fn a_plain_wheel_with_a_low_rim_is_found_at_every_pull() {
    // A rim on both faces of a thinner web is one wall. The first is the example of the review: a web
    // of 2 mm, and a rim 3 mm wide and 4 mm tall in all.
    for (web, wide, out) in [(2.0, 3.0, 1.0), (1.5, 2.25, 0.75), (2.5, 3.125, 1.0)] {
        for (run, found) in walls(&wheel(web, wide, out), "Part", &[1.0]) {
            let one: Vec<_> = found.iter().map(|f| range(f)).collect();
            let right = matches!(one[..], [(lo, hi)]
                if (lo - web).abs() < 0.015 && (hi - wide).abs() < 0.1);
            assert!(right, "web {web}, rim {wide}, {out} out, {run}: {found:?}");
        }
    }
}

#[test]
fn the_wheel_of_the_0_3_9_notes_is_found_as_they_say() {
    // CamCraftLabs#1303: 0.3.8 gave no finding on this wheel at any of these pulls. With the rim 1 mm
    // out it already gave one, so the notes must not name that height.
    let notes = include_str!("../CHANGELOG.md");
    let example = "a 2 mm web and a rim 2.6 mm wide that stands out 1.1 mm on each side: \
                   0.3.8 gave no finding, now it says 2.00 to about 2.7 mm";
    assert!(notes.contains(example), "the example of the notes changed");
    for (run, found) in walls(&wheel(2.0, 2.6, 1.1), "Part", &[1.0]) {
        let one: Vec<_> = found.iter().map(|f| range(f)).collect();
        let right = matches!(one[..], [(lo, hi)]
            if (lo - 2.0).abs() < 0.005 && (hi - 2.7).abs() <= 0.055);
        assert!(right, "{run}: {found:?}");
    }
}

#[test]
fn a_filleted_cup_on_a_low_sloped_ring_gives_no_wall_variance() {
    // Wall and floor of one thickness, a fillet between them, and a ring 0.4 times as high as it is
    // wide, sloped on both sides. The ring was found at every pull at 2 mm: up to 2.00, 3.11 and 3.30 mm.
    for (wall, wide, fillet) in [(1.5, 2.55, 0.75), (2.0, 4.0, 2.0), (2.5, 4.25, 1.25)] {
        let (inner, slope, high) = (20.0 - wide, 0.12 * wide, 0.4 * wide);
        let side = 20.0 - wall;
        let mut cup = lines(&[
            [6.0, 0.0],
            [inner, 0.0],
            [inner, -0.4 * high],
            [inner + slope, -0.7 * high],
            [inner + slope, -high],
            [20.0 - slope, -high],
            [20.0 - slope, -0.7 * high],
            [20.0, -0.4 * high],
            [20.0, 15.0],
            [side, 15.0],
        ]);
        let up = wall + fillet;
        cup.push(To::Hollow([side, up], [side - fillet, up]));
        cup.extend(lines(&[[side - fillet, wall], [6.0, wall]]));
        for (run, found) in walls(&turned_step(&cup), "Part", &[2.0]) {
            assert!(
                found.is_empty(),
                "wall {wall}, ring {wide}, {run}: {found:?}"
            );
        }
    }
}
