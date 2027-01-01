//! A face that is a whole closed surface has no boundary: a ball, a ring, and a closed hollow inside
//! a block are read and rated in each way that a file may write them (CamCraftLabs#1630).
//! Provenance: our own tests; the volumes and areas are textbook geometry.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use std::f64::consts::PI;
use stepgen::whole::{BOUNDS, ball, cube_with_hollow, ring};

const BALL: f64 = 4.0 / 3.0 * PI * 1000.0;

/// Within `share` of what it must be.
fn near(got: f64, want: f64, share: f64, what: &str) {
    assert!(
        (got - want).abs() <= share * want,
        "{what}: {got} for {want}"
    );
}

/// Rated from the top, and from all six sides.
fn rated(text: &str) -> [Analysis; 2] {
    let b = step::read(text).expect("read");
    let six = Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    [Settings::default(), six].map(|s| analyze("part", &b, &s).expect("analyze"))
}

#[test]
fn a_ball_is_read_with_its_volume_and_rated_as_a_turned_part() {
    for b in BOUNDS {
        for o in [[0.0; 3], [40.0, -7.0, 12.0]] {
            let text = ball(o, 10.0, b);
            let part = step::read(&text).expect("read");
            assert_eq!(part.faces.len(), 1, "{b:?}");
            assert_eq!(part.faces[0].kind, "sphere");
            near(part.volume, BALL, 0.01, "volume");
            near(part.faces[0].area, 400.0 * PI, 0.01, "area");
            let (lo, hi) = part.bbox();
            for i in 0..3 {
                assert!((lo[i] - o[i] + 10.0).abs() < 0.11, "{b:?}: {lo:?}");
                assert!((hi[i] - o[i] - 10.0).abs() < 0.11, "{b:?}: {hi:?}");
            }
            for a in rated(&text) {
                let ways: Vec<&str> = a.other_ways.iter().map(|w| w.id.as_str()).collect();
                assert!(ways.contains(&"turn"), "{b:?}: {ways:?}");
                assert!(!a.verdict.contains("sheet"), "{}", a.verdict);
            }
        }
    }
}

#[test]
fn a_full_ring_is_read_with_its_volume_and_rated() {
    for b in BOUNDS {
        let text = ring(20.0, 5.0, b);
        let part = step::read(&text).expect("read");
        assert_eq!(part.faces[0].kind, "torus", "{b:?}");
        near(part.volume, 2.0 * PI * PI * 20.0 * 25.0, 0.02, "volume");
        near(part.faces[0].area, 4.0 * PI * PI * 100.0, 0.02, "area");
        for a in rated(&text) {
            let ways: Vec<&str> = a.other_ways.iter().map(|w| w.id.as_str()).collect();
            assert!(ways.contains(&"turn"), "{b:?}: {ways:?}");
        }
    }
}

#[test]
fn no_cutter_reaches_a_closed_hollow_inside_a_block() {
    for b in BOUNDS {
        for turned in [true, false] {
            let text = cube_with_hollow(40.0, 10.0, turned, b);
            let part = step::read(&text).expect("read");
            assert_eq!(part.faces.len(), 7, "{b:?} {turned}");
            near(part.volume, 64000.0 - BALL, 0.002, "volume");
            let hollow = part.faces.iter().find(|f| f.kind == "sphere");
            let hollow = hollow.expect("hollow").id;
            for a in rated(&text) {
                let want = "cannot be made in one piece: no tool gets into a closed room";
                assert_eq!(a.verdict, want);
                let all = a.report.findings.iter().zip(&a.marks);
                let mut under = all.filter(|(f, _)| f.rule_id == "MACH-UNDERCUT");
                let named = under.any(|(_, m)| m.faces == [hollow]);
                assert!(named, "{b:?} {turned}: {:?}", a.report.findings);
            }
        }
    }
}
