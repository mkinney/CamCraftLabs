//! Provenance: our own regression for CamCraftLabs#1380: a foot ring twice as wide as the wall of its cup,
//! or a little more, and nearly as high as it is wide, gives no MOLD-WALL-VAR, as the plugin reads it. The
//! middle of such a ring is on the inner face of the wall: on the flat strips of the mesh the way up from
//! it can start in the air inside the cup.

mod turned_step;

use mold::Settings;
use turned_step::{lines, turned_step};

/// The MOLD-WALL-VAR ranges at 20 and at 45 degrees, at 2 mm, on a cup of radius 20 and `wall`, 15 mm
/// tall, with a floor `floor` thick on a ring `wide` times as wide as the wall and `high` times as high
/// as the ring is wide.
fn ranges(wall: f64, floor: f64, wide: f64, high: f64) -> Vec<Vec<String>> {
    let ring = wide * wall;
    let (inner, side, tip) = (20.0 - ring, 20.0 - wall, -high * ring);
    let step = turned_step(&lines(&[
        [6.0, 0.0],
        [inner, 0.0],
        [inner, tip],
        [20.0, tip],
        [20.0, 15.0],
        [side, 15.0],
        [side, floor],
        [6.0, floor],
    ]));
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let at = |pull| {
        let s = Settings {
            pull,
            spacing: 2.0,
            ..Settings::default()
        };
        let c = moldability_plugin::check(&step, &s, &["Cup".to_string()], &[]).expect("plugin");
        (c.check.report.findings.iter())
            .filter(|f| f.rule_id == "MOLD-WALL-VAR")
            .map(|f| f.why.measured.clone().unwrap_or_default())
            .collect()
    };
    vec![at([0.34202, 0.0, 0.93969]), at([half, 0.0, half])]
}

#[test]
fn a_high_foot_ring_twice_as_wide_as_the_wall_is_no_wall() {
    for (wall, wide, high) in [
        (1.5, 2.0, 0.8),
        (1.5, 2.0, 0.88),
        (1.5, 2.0, 0.95),
        (1.5, 2.1, 0.6),
        (1.5, 2.3, 0.6),
        (2.0, 2.0, 0.95),
        (2.5, 2.0, 0.95),
    ] {
        let found = ranges(wall, wall, wide, high);
        assert!(
            found.iter().all(Vec::is_empty),
            "wall {wall}, ring {wide} wide and {high} high: {found:?}"
        );
    }
}

/// With a floor thicker than the wall the finding stays, and it ends at the floor, not at the width of
/// the ring.
#[test]
fn a_thick_floor_on_such_a_ring_keeps_its_finding() {
    for (wide, high) in [(2.0, 0.8), (2.1, 0.6)] {
        let found = ranges(1.5, 2.25, wide, high);
        assert!(
            (found.iter()).all(|f| f.len() == 1 && f[0].contains("to 2.25 mm")),
            "ring {wide} wide and {high} high: {found:?}"
        );
    }
}
