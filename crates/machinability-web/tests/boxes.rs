//! A box whose walls run into each other is no bent sheet, and one with open or notched corners is
//! (CamCraftLabs#1629); a ball, a ring and a closed hollow as SolidCraft writes them get a rating
//! (CamCraftLabs#1630).
//! Provenance: our own tests and our own parts (tools/solidcraft-parts/boxes), exported by SolidCraft.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;

fn rated(part: &str) -> Analysis {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/machinability");
    let text = std::fs::read_to_string(format!("{dir}/{part}.step")).expect(part);
    let b = step::read(&text).expect(part);
    analyze(part, &b, &Settings::default()).expect(part)
}

fn has(a: &Analysis, rule: &str) -> bool {
    a.report.findings.iter().any(|f| f.rule_id == rule)
}

fn ways(a: &Analysis) -> Vec<&str> {
    a.other_ways.iter().map(|w| w.id.as_str()).collect()
}

#[test]
fn a_box_with_a_closed_corner_gets_no_word_about_sheet() {
    for part in [
        "boxes/closed_box",
        "boxes/closed_box_thick",
        "boxes/round_floor_box",
        "boxes/one_corner_box",
        "boxes/three_wall_box",
        "other-ways/square_tube",
    ] {
        let a = rated(part);
        let sheet = |f: &&findings::Finding| f.rule_id.starts_with("MACH-SHEET");
        let found: Vec<_> = a.report.findings.iter().filter(sheet).collect();
        assert!(found.is_empty(), "{part}: {found:?}");
        assert!(!a.verdict.contains("sheet"), "{part}: {}", a.verdict);
        assert!(!ways(&a).contains(&"bend"), "{part}: {:?}", ways(&a));
    }
}

#[test]
fn the_two_boxes_of_the_report_are_rated_as_milled_parts() {
    for part in ["boxes/closed_box", "boxes/closed_box_thick"] {
        let a = rated(part);
        assert!(a.score > 70.0, "{part}: {}", a.score);
        assert!(!a.verdict.starts_with("impossible"), "{}", a.verdict);
    }
}

#[test]
fn a_part_that_unrolls_to_one_flat_piece_keeps_the_advice() {
    for (part, flat) in [
        ("boxes/open_corner_box", [2.0, 62.2, 82.2]),
        ("boxes/notched_corner_box", [2.0, 62.2, 82.2]),
        ("boxes/hat", [2.0, 40.0, 122.4]),
        ("other-ways/l_bracket", [2.0, 30.0, 96.5]),
        ("other-ways/u_channel", [1.5, 50.0, 101.4]),
        ("other-ways/z_bracket", [2.0, 40.0, 88.2]),
        // With the hem: 93.06 mm without it, its leg of 8 mm, and pi x (0.25 + 0.445 x 1.5).
        ("parts/sheet_bracket", [1.5, 30.0, 103.94]),
    ] {
        let a = rated(part);
        assert!(has(&a, "MACH-SHEET-PART"), "{part}");
        assert!(a.verdict.contains("bent from sheet"), "{}", a.verdict);
        let bend = a.other_ways.iter().find(|w| w.id == "bend");
        let size = bend.and_then(|w| w.size).expect(part);
        let near = size.iter().zip(flat).all(|(x, y)| (x - y).abs() < 0.06);
        assert!(near, "{part}: {size:?} for {flat:?}");
    }
}

#[test]
fn a_ball_a_ring_and_a_closed_hollow_get_a_rating() {
    for part in ["boxes/ball", "boxes/ring"] {
        assert!(ways(&rated(part)).contains(&"turn"), "{part}");
    }
    let a = rated("boxes/ball_in_block");
    assert!(a.verdict.starts_with("impossible"), "{}", a.verdict);
    assert!(has(&a, "MACH-UNDERCUT"));
}

/// Two walls at an inside corner of the floor, each on its own bend: low ones lie beside each other in
/// the flat, and high ones would lie on each other.
#[test]
fn legs_that_lie_on_each_other_in_the_flat_are_no_sheet() {
    for (high, is_sheet) in [(6.0, true), (30.0, false)] {
        let text = stepgen::flats::corner_walls(high);
        let b = step::read(&text).expect("read");
        let bends = 2.0 * 52.0 * std::f64::consts::PI;
        let want = 6156.0 * 2.0 + 2.0 * 52.0 * 2.0 * high + bends;
        assert!((b.volume - want).abs() < 1e-3 * want, "{} {want}", b.volume);
        let a = analyze("walls", &b, &Settings::default()).expect("rated");
        assert_eq!(
            has(&a, "MACH-SHEET-PART"),
            is_sheet,
            "{high}: {}",
            a.verdict
        );
    }
}
