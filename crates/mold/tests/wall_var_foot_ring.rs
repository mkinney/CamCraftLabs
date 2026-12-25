//! Provenance: our own regression for CamCraftLabs#1203: MOLD-WALL-VAR on a cup with a low foot ring
//! under its floor, and on a wheel with a rib close beside its rim. The profiles are those of the two
//! late reviews of CamCraftLabs#1196.
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

/// One run: its material, its name, and the thickness ranges that it finds.
type Run = (&'static str, String, Vec<(f64, f64)>);

/// The thickness range of each MOLD-WALL-VAR finding on `part`, over all pulls and both materials at
/// 2 and 1 mm, with the material and the run.
fn ranges(part: &Brep) -> Vec<Run> {
    let mut out = Vec::new();
    for pull in [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]] {
        for material in ["pp", "abs"] {
            for spacing in [2.0, 1.0] {
                let s = Settings {
                    material: material.into(),
                    spacing,
                    pull,
                    ..Settings::default()
                };
                let c = mold::check("part", part, &s).expect("check");
                let found = (c.report.findings.iter())
                    .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                    .map(|f| range(f.why.measured.as_deref().unwrap_or_default()))
                    .collect();
                out.push((material, format!("{pull:?} {material} at {spacing}"), found));
            }
        }
    }
    out
}

/// The range that a finding writes, as in "variation 50.0 % (2.00 to 3.00 mm, ...".
fn range(found: &str) -> (f64, f64) {
    let read = || {
        let (lo, rest) = found.split_once('(')?.1.split_once(" to ")?;
        Some((lo.parse().ok()?, rest.split_once(" mm")?.0.parse().ok()?))
    };
    read().expect("a range in the finding")
}

/// True when `found` is the one range `want`, within 0.015 mm.
fn is(found: &[(f64, f64)], want: (f64, f64)) -> bool {
    matches!(found, [(lo, hi)] if (lo - want.0).abs() < 0.015 && (hi - want.1).abs() < 0.015)
}

#[test]
fn a_low_foot_ring_under_an_even_cup_is_no_wall() {
    // Wall and floor 1.5 mm; the ring is 1 mm high, 2.55 mm wide at its foot and 1.95 mm at its tip.
    let cup = [
        [6.0, 0.0],
        [17.45, 0.0],
        [17.45, -0.4],
        [17.75, -0.7],
        [17.75, -1.0],
        [19.7, -1.0],
        [19.7, -0.7],
        [20.0, -0.4],
        [20.0, 15.0],
        [18.5, 15.0],
        [18.5, 1.5],
        [6.0, 1.5],
    ];
    for steps in [48, 64, 96, 128] {
        for (_, run, found) in ranges(&turned(&cup, steps)) {
            assert!(found.is_empty(), "{steps} steps, {run}: {found:?}");
        }
    }
    // The same section drawn straight: a wall on its foot, with the floor beside it.
    for (_, run, found) in ranges(&prism(&cup, 20.0)) {
        assert!(found.is_empty(), "straight, {run}: {found:?}");
    }
}

#[test]
fn a_cup_with_a_foot_ring_varies_by_its_floor_and_wall_only() {
    // Floor 2.5 mm, wall 3 mm: 17 %, over the limit of pp and under that of abs. The ring is 2.25 mm
    // high and 4.5 mm wide.
    let cup = [
        [6.0, 0.0],
        [19.5, 0.0],
        [19.5, -0.45],
        [20.0625, -1.575],
        [20.0625, -2.25],
        [23.4375, -2.25],
        [23.4375, -1.575],
        [24.0, -0.45],
        [24.0, 14.5],
        [21.0, 14.5],
        [21.0, 2.5],
        [6.0, 2.5],
    ];
    for (material, run, found) in ranges(&turned(&cup, 48)) {
        let right = if material == "pp" {
            is(&found, (2.5, 3.0))
        } else {
            found.is_empty()
        };
        assert!(right, "{run}: {found:?}");
    }
}

#[test]
fn a_few_microns_of_the_wall_do_not_make_the_foot_ring_a_wall() {
    // Floor 2.5 mm; the ring is 1.875 mm high and 3.75 mm wide.
    for wall in [2.5, 2.505] {
        let cup = [
            [6.0, 0.0],
            [20.25, 0.0],
            [20.25, -0.375],
            [20.71875, -1.3125],
            [20.71875, -1.875],
            [23.53125, -1.875],
            [23.53125, -1.3125],
            [24.0, -0.375],
            [24.0, 15.0],
            [24.0 - wall, 15.0],
            [24.0 - wall, 2.5],
            [6.0, 2.5],
        ];
        for (_, run, found) in ranges(&turned(&cup, 96)) {
            assert!(found.is_empty(), "a wall of {wall}, {run}: {found:?}");
        }
    }
}

#[test]
fn a_wheel_with_a_rib_close_beside_its_rim_is_found() {
    // The wheel of CamCraftLabs#1194 with a rib 2 mm wide and 4 mm tall on its web, 1 mm from the rim.
    let wheel = [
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
        [16.0, 2.0],
        [16.0, 6.0],
        [14.0, 6.0],
        [14.0, 2.0],
        [6.0, 2.0],
    ];
    for (_, run, found) in ranges(&turned(&wheel, 48)) {
        assert!(is(&found, (2.0, 3.0)), "{run}: {found:?}");
    }
}

#[test]
fn a_rim_that_is_thinner_on_the_other_face_keeps_its_thickness() {
    // A web of 2 mm; the rim is 3.6 mm thick and 1.8 mm high on one face, 2.88 mm thick and as high on
    // the other. The thinner half is no wall of its own, as the wall of a cup over its foot ring is.
    let wheel = [
        [6.0, 0.0],
        [16.4, 0.0],
        [16.4, -0.36],
        [17.3, -1.26],
        [17.3, -1.8],
        [20.0, -1.8],
        [20.0, 4.88],
        [17.84, 4.88],
        [17.84, 4.016],
        [17.12, 2.576],
        [17.12, 2.0],
        [6.0, 2.0],
    ];
    let runs = ranges(&turned(&wheel, 48)).into_iter();
    for (_, run, found) in runs.filter(|r| r.1.ends_with("at 1")) {
        assert!(is(&found, (2.0, 3.6)), "{run}: {found:?}");
    }
}

/// A cup 15 mm tall with walls and floor of 1.5 mm, a fillet of `r` inside, and a foot ring `wide` and
/// 0.4 times as high, sloped on both sides.
fn filleted(wide: f64, r: f64) -> Vec<[f64; 2]> {
    let (inner, slope, high) = (20.0 - wide, 0.12 * wide, 0.4 * wide);
    let mut cup = vec![
        [6.0, 0.0],
        [inner, 0.0],
        [inner, -0.4 * high],
        [inner + slope, -0.7 * high],
        [inner + slope, -high],
        [20.0 - slope, -high],
        [20.0 - slope, -0.7 * high],
        [20.0, -0.4 * high],
        [20.0, 15.0],
        [18.5, 15.0],
    ];
    for k in 0..=6 {
        let a = std::f64::consts::FRAC_PI_2 * f64::from(k) / 6.0;
        cup.push([18.5 - r + r * a.cos(), 1.5 + r - r * a.sin()]);
    }
    cup.push([6.0, 1.5]);
    cup
}

#[test]
fn a_fillet_in_the_cup_does_not_make_the_foot_ring_a_wall() {
    // The cups of the reviews of CamCraftLabs#1207. Just past the floor the fillet makes the part about
    // as wide as the ring. What is left on some of them is older than CamCraftLabs#1194 and not the
    // width of the ring: 2.7 mm, its height with the floor, and 1.71 mm.
    for (wide, r) in [(3.0, 0.75), (3.0, 1.5), (2.55, 1.5), (2.25, 1.5)] {
        for steps in [48, 96] {
            for (_, run, found) in ranges(&turned(&filleted(wide, r), steps)) {
                let ring = found.iter().any(|f| f.1 > 0.95 * wide);
                assert!(
                    !ring,
                    "ring {wide}, fillet {r}, {steps} steps, {run}: {found:?}"
                );
            }
        }
    }
}

#[test]
fn a_taller_thin_half_with_a_thinner_tip_keeps_the_rim() {
    // A web of 2 mm; the rim is 3 mm thick and 1.8 mm high on one face, 2.25 mm thick and 3.15 mm high
    // on the other, and slopes there to a tip of 1.6875 mm.
    let wheel = [
        [6.0, 0.0],
        [19.0, 0.0],
        [19.0, -0.36],
        [19.75, -1.26],
        [19.75, -1.8],
        [22.0, -1.8],
        [22.0, 5.15],
        [20.3125, 5.15],
        [20.3125, 4.205],
        [19.75, 2.63],
        [19.75, 2.0],
        [6.0, 2.0],
    ];
    let runs = ranges(&turned(&wheel, 64)).into_iter();
    for (_, run, found) in runs.filter(|r| r.1.ends_with("at 2")) {
        assert!(is(&found, (2.0, 3.0)), "{run}: {found:?}");
    }
}

#[test]
fn a_plate_with_a_thick_end_is_found_at_every_pull() {
    // A plate of 2 mm with a square step on both faces to an end that is taller than it is wide (the
    // review of CamCraftLabs#1268).
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for (tall, wide) in [(3.5, 2.4), (4.0, 3.0)] {
        let (lo, hi, inner) = (1.0 - tall / 2.0, 1.0 + tall / 2.0, 30.0 - wide);
        let end = [
            [0.0, 0.0],
            [inner, 0.0],
            [inner, lo],
            [30.0, lo],
            [30.0, hi],
            [inner, hi],
            [inner, 2.0],
            [0.0, 2.0],
        ];
        for pull in [[0.0, 0.0, 1.0], [0.34202, 0.0, 0.93969], [half, 0.0, half]] {
            let s = Settings {
                spacing: 2.0,
                pull,
                ..Settings::default()
            };
            let c = mold::check("part", &prism(&end, 20.0), &s).expect("check");
            let found: Vec<_> = (c.report.findings.iter())
                .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                .map(|f| range(f.why.measured.as_deref().unwrap_or_default()))
                .collect();
            assert!(
                is(&found, (2.0, wide)),
                "end {tall} x {wide}, {pull:?}: {found:?}"
            );
        }
    }
}
