//! Provenance: our own regression for CamCraftLabs#1365: channels whose base is thicker than their
//! walls keep their MOLD-WALL-VAR when a groove runs along the base, and when the side flanges are
//! flush with it. On the fine mesh of the mold crate; the plugin's mesh of the same shapes, turned in
//! space, is in `crates/moldability-plugin/tests/wall_var_groove.rs`.
mod turned_parts;

use mold::Settings;
use turned_parts::prism;

const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

fn found(outline: &[[f64; 2]], pull: [f64; 3], spacing: f64) -> Vec<String> {
    let s = Settings {
        spacing,
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", &prism(outline, 40.0), &s).expect("check");
    (c.report.findings.iter())
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// A slot 1 mm wide and 2 mm deep along the underside of a base 4 mm thick, walls 2 mm: the land on
/// each side of the slot is no foot ring.
#[test]
fn a_slot_along_the_base_of_a_channel_keeps_the_finding() {
    let outline = [
        [-4.0, 0.0],
        [-0.5, 0.0],
        [-0.5, 2.0],
        [0.5, 2.0],
        [0.5, 0.0],
        [4.0, 0.0],
        [4.0, 25.0],
        [2.0, 25.0],
        [2.0, 4.0],
        [-2.0, 4.0],
        [-2.0, 25.0],
        [-4.0, 25.0],
    ];
    for pull in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [HALF, 0.0, HALF]] {
        for spacing in [1.0, 2.0] {
            let found = found(&outline, pull, spacing);
            assert!(
                found.len() == 1 && found[0].contains("2.00 to 3.50 mm"),
                "{pull:?} at {spacing}: {found:?}"
            );
        }
    }
}

/// Near the end of such a channel the least chord of its narrow floor slants through the corner, and
/// the end face is no tip of a foot ring.
#[test]
fn a_channel_with_flush_flanges_keeps_the_finding() {
    for (wall, slot, base, tall, range) in [
        (1.5, 3.0, 2.25, 25.0, "1.50 to 2.25 mm"),
        (2.0, 2.0, 3.0, 12.0, "2.00 to 3.00 mm"),
    ] {
        let (inner, outer) = (slot / 2.0, slot / 2.0 + wall);
        let end = outer + 10.0;
        let outline = [
            [-end, 0.0],
            [end, 0.0],
            [end, wall],
            [outer, wall],
            [outer, tall],
            [inner, tall],
            [inner, base],
            [-inner, base],
            [-inner, tall],
            [-outer, tall],
            [-outer, wall],
            [-end, wall],
        ];
        let found = found(&outline, [HALF, 0.0, HALF], 1.0);
        assert!(
            found.len() == 1 && found[0].contains(range),
            "wall {wall}: {found:?}"
        );
    }
}
