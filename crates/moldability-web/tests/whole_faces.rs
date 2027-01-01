//! Moldability reads a face that is a whole closed surface with the same reader (CamCraftLabs#1630):
//! a ball, a ring and a block with a closed hollow are checked, and a part with a face that cannot be
//! read is still refused, because a mold is made from every face.
//! Provenance: our own tests and test geometry.

// The STEP writer of machinability-web's tests; what this file does not use is dead code here.
#[allow(dead_code)]
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use machinability_web::step;
use mold::{Settings, check};
use stepgen::whole::{BOUNDS, ball, cube_with_hollow, ring};

#[test]
fn a_ball_a_ring_and_a_closed_hollow_are_checked() {
    for b in BOUNDS {
        for (what, text) in [
            ("ball", ball([0.0; 3], 10.0, b)),
            ("ring", ring(20.0, 5.0, b)),
            ("hollow", cube_with_hollow(40.0, 10.0, true, b)),
            ("hollow", cube_with_hollow(40.0, 10.0, false, b)),
        ] {
            let part = step::read(&text).unwrap_or_else(|e| panic!("{what} {b:?}: {e}"));
            let checked = check("part.step", &part, &Settings::default()).expect("check");
            if what == "hollow" {
                // No mold half reaches it.
                let undercut = |r: &str| r.contains("UNDERCUT");
                let all = checked.report.findings.iter();
                let all: Vec<&str> = all.map(|f| f.rule_id.as_str()).collect();
                assert!(all.iter().any(|r| undercut(r)), "{b:?}: {all:?}");
            }
        }
    }
}

#[test]
fn a_part_with_a_face_that_cannot_be_read_is_refused_by_name() {
    let torn = stepgen::saddle_block([20.0, 24.0, 20.0, 24.0], 3.0);
    let e = step::read(&torn).expect_err("torn");
    assert!(e.contains("face 0"), "{e}");
}
