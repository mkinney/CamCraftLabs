//! Provenance: our own regression for CamCraftLabs#1213: MOLD-WALL-VAR on the wheel of
//! CamCraftLabs#1194 on fine meshes, and on low rims and foot rings whose measures part in the same way
//! and are no wall (the reviews of CamCraftLabs#1252).
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

/// What MOLD-WALL-VAR measures on `part` in one run.
fn found(part: &Brep, pull: [f64; 3], material: &str, spacing: f64) -> Vec<String> {
    let s = Settings {
        material: material.into(),
        spacing,
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    (c.report.findings.iter())
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// True for exactly one finding from 2 to 3 mm, within 0.015 mm.
fn is_two_to_three(found: &[String]) -> bool {
    let near = |s: &str, want: f64| s.parse::<f64>().is_ok_and(|x| (x - want).abs() < 0.015);
    let [one] = found else {
        return false;
    };
    (one.split_once('('))
        .and_then(|x| x.1.split_once(" mm"))
        .and_then(|r| r.0.split_once(" to "))
        .is_some_and(|(lo, hi)| near(lo, 2.0) && near(hi, 3.0))
}

/// The wheel of CamCraftLabs#1194: a web 2 mm thick with a rim 3 mm thick and 5 mm tall in all; each tip
/// slopes on its inner side to 2.25 mm.
const WHEEL: [[f64; 2]; 12] = [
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
    [6.0, 2.0],
];

/// The runs of the wheel at these steps, pull z and pp, without exactly one finding from 2 to 3 mm.
fn missed(steps: &[usize], spacings: &[f64]) -> Vec<String> {
    let mut bad = Vec::new();
    for &steps in steps {
        let part = turned(&WHEEL, steps);
        for &spacing in spacings {
            let found = found(&part, Z, "pp", spacing);
            if !is_two_to_three(&found) {
                bad.push(format!("{steps} steps at {spacing}: {found:?}"));
            }
        }
    }
    bad
}

#[test]
fn the_wheel_is_found_at_the_steps_of_the_issue() {
    // At 1 mm `main` missed 128 and 144 steps, at 0.5 mm 112, 120, 128, 160 and 192. All four spacings
    // of the issue are in `the_wheel_is_found_at_every_step_count`.
    let steps = [48, 64, 96, 100, 112, 120, 128, 144, 160, 192];
    let bad = missed(&steps, &[1.0, 0.5]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_wheel_is_found_where_no_arc_of_its_rim_has_a_ball_that_fills_it() {
    let bad = missed(&[124, 136], &[2.0, 1.0, 0.7, 0.5]);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
#[ignore = "every step count of the issue, for a release build"]
fn the_wheel_is_found_at_every_step_count() {
    let steps: Vec<usize> = (48..=192).collect();
    let bad: Vec<String> = std::thread::scope(|s| {
        let runs: Vec<_> = (steps.chunks(steps.len().div_ceil(6)))
            .map(|part| s.spawn(move || missed(part, &[2.0, 1.0, 0.7, 0.5])))
            .collect();
        (runs.into_iter())
            .flat_map(|r| r.join().expect("a run"))
            .collect()
    });
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_wheel_is_found_at_every_pull_and_material() {
    let part = turned(&WHEEL, 112);
    for pull in [X, Y, Z] {
        for material in ["pp", "abs"] {
            for spacing in [1.0, 0.7] {
                let found = found(&part, pull, material, spacing);
                assert!(
                    is_two_to_three(&found),
                    "{pull:?} {material} at {spacing}: {found:?}"
                );
            }
        }
    }
}

/// Asserts that the part has no finding at 1 mm, at the given pulls and both materials.
fn is_even(name: &str, part: &Brep, pulls: &[[f64; 3]]) {
    for &pull in pulls {
        for material in ["pp", "abs"] {
            let found = found(part, pull, material, 1.0);
            assert!(found.is_empty(), "{name}, {pull:?} {material}: {found:?}");
        }
    }
}

#[test]
fn a_low_rim_drawn_straight_is_no_wall() {
    // A plate of 2 mm with a rim 3 mm wide and 1.5 mm high on one face.
    let rim = [
        [6.0, 0.0],
        [20.0, 0.0],
        [20.0, 3.5],
        [17.9, 3.5],
        [17.9, 3.05],
        [17.0, 2.45],
        [17.0, 2.0],
        [6.0, 2.0],
    ];
    is_even("straight rim", &prism(&rim, 20.0), &[X, Y, Z]);
}

#[test]
fn a_low_rim_turned_is_no_wall() {
    // Plates of 1.5 mm with a rim on one face: 2.4 mm wide and 1.2 mm high, and 1.95 by 0.975 mm.
    let wide = [
        [6.0, 0.0],
        [18.0, 0.0],
        [18.0, 2.7],
        [16.2, 2.7],
        [16.2, 2.34],
        [15.6, 1.86],
        [15.6, 1.5],
        [6.0, 1.5],
    ];
    let narrow = [
        [4.0, 0.0],
        [18.0, 0.0],
        [18.0, 2.475],
        [16.44, 2.475],
        [16.44, 2.1825],
        [16.05, 1.7925],
        [16.05, 1.5],
        [4.0, 1.5],
    ];
    for steps in [48, 64, 96, 128] {
        is_even(&format!("wide, {steps} steps"), &turned(&wide, steps), &[Z]);
        is_even(
            &format!("narrow, {steps} steps"),
            &turned(&narrow, steps),
            &[Z],
        );
    }
}

#[test]
fn a_foot_ring_under_an_even_cup_drawn_straight_is_no_wall() {
    // Wall and floor of 2.5 mm; the ring is 3.75 mm wide and 1.5 mm high.
    let cup = [
        [6.0, 0.0],
        [16.25, 0.0],
        [16.25, -0.6],
        [17.0, -1.05],
        [17.0, -1.5],
        [20.0, -1.5],
        [20.0, 15.0],
        [17.5, 15.0],
        [17.5, 2.5],
        [6.0, 2.5],
    ];
    is_even("cup", &prism(&cup, 20.0), &[X, Y, Z]);
}
