//! Provenance: our own regression for CamCraftLabs#1365, on the plugin's mesh of a STEP: channels with a
//! thick base keep their MOLD-WALL-VAR at each turn in space, with a groove along the base or with
//! flanges flush with it; and a foot ring twice as wide as the wall and nearly as high as it is wide
//! gives none.

mod prism_step;
mod turned_step;

use mold::Settings;
use prism_step::{prism_step, turn};
use turned_step::{lines, turned_step};

const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// How the parts are turned: an axis and the degrees about it.
const TURNS: [([f64; 3], f64); 4] = [
    ([0.0, 0.0, 1.0], 0.0),
    ([0.0, 0.0, 1.0], 45.0),
    ([1.0, 0.0, 0.0], 45.0),
    ([0.0, 1.0, 0.0], 30.0),
];

fn found(step: &str, pull: [f64; 3], spacing: f64) -> Vec<String> {
    let s = Settings {
        pull,
        spacing,
        ..Settings::default()
    };
    let c = moldability_plugin::check(step, &s, &["Part".to_string()], &[]).expect("plugin");
    (c.check.report.findings.iter())
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// The channel of `outline`, turned with its pull, gives one finding whose range starts at `wall`.
fn assert_kept(what: &str, outline: &[[f64; 2]], wall: &str, turns: &[([f64; 3], f64)]) {
    let from = format!("({wall} to ");
    let mut lost = Vec::new();
    for &(axis, degrees) in turns {
        let step = prism_step(outline, 40.0, |p| turn(p, axis, degrees));
        for pull in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [HALF, 0.0, HALF]] {
            let found = found(&step, turn(pull, axis, degrees), 1.0);
            if found.len() != 1 || !found[0].contains(&from) {
                lost.push(format!(
                    "{what}, {degrees} about {axis:?}, {pull:?}: {found:?}"
                ));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// The land between the groove and the side of the base is no foot ring: the groove is narrower than
/// the land.
#[test]
fn a_groove_along_the_base_of_a_channel_keeps_the_finding() {
    for (wall, half, base, slot, deep) in [
        (2.0, 4.0, 4.0, 1.0, 2.0),
        (2.5, 7.0, 3.75, 2.0, 1.25),
        (2.5, 4.0, 5.0, 2.0, 2.5),
    ] {
        let g = slot / 2.0;
        let inner = half - wall;
        let outline = [
            [-half, 0.0],
            [-g, 0.0],
            [-g, deep],
            [g, deep],
            [g, 0.0],
            [half, 0.0],
            [half, 25.0],
            [inner, 25.0],
            [inner, base],
            [-inner, base],
            [-inner, 25.0],
            [-half, 25.0],
        ];
        let what = format!("wall {wall}, base {base}, groove {slot} x {deep}");
        assert_kept(&what, &outline, &format!("{wall:.2}"), &TURNS);
    }
}

/// The end of a channel is no tip of a foot ring. At the other two turns the samples on the narrow floor
/// are too few for a main wall, with or without the rule for foot rings.
#[test]
fn a_channel_with_flush_flanges_keeps_the_finding() {
    let outline = [
        [-13.5, 0.0],
        [13.5, 0.0],
        [13.5, 2.0],
        [3.5, 2.0],
        [3.5, 25.0],
        [1.5, 25.0],
        [1.5, 3.5],
        [-1.5, 3.5],
        [-1.5, 25.0],
        [-3.5, 25.0],
        [-3.5, 2.0],
        [-13.5, 2.0],
    ];
    assert_kept("flush flanges", &outline, "2.00", &TURNS[..2]);
}

/// The middle of a ring twice as wide as the wall is on the inner face of the wall: on the flat strips
/// of the mesh the way up from it can start in the air inside the cup.
#[test]
fn a_high_foot_ring_twice_as_wide_as_the_wall_gives_none() {
    let mut bad = Vec::new();
    for wall in [1.5, 2.0, 2.5] {
        for high in [0.6, 0.8, 0.88, 0.95] {
            let wide = 2.0 * wall;
            let (inner, side, tip) = (20.0 - wide, 20.0 - wall, -high * wide);
            let step = turned_step(&lines(&[
                [6.0, 0.0],
                [inner, 0.0],
                [inner, tip],
                [20.0, tip],
                [20.0, 15.0],
                [side, 15.0],
                [side, wall],
                [6.0, wall],
            ]));
            for pull in [[0.0, 0.0, 1.0], [0.34202, 0.0, 0.93969], [HALF, 0.0, HALF]] {
                for spacing in [1.0, 2.0] {
                    let found = found(&step, pull, spacing);
                    if !found.is_empty() {
                        bad.push(format!(
                            "wall {wall}, ring {high} high, {pull:?} at {spacing}: {found:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
