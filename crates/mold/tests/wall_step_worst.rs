//! The row of a repeated wall step gives the largest change that any samples show there (review of
//! CamCraftLabs#977). Provenance: our own test part.

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;

use machinability::brep::Brep;
use mold::Settings;
use ribbed_plate::{add_moved, prism, turned};

/// Four plates about an axis, each from 2 to 2.4 mm thick over 0.9 mm. The samples of the rule reach
/// only 0.33 mm of the change, and the samples of the other rules all of it.
#[test]
fn a_repeated_step_gives_its_largest_change() {
    let outline = [
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 2.4],
        [2.9, 2.4],
        [2.0, 2.0],
        [0.0, 2.0],
    ];
    let empty = || Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let mut arm = empty();
    let plate = prism(&outline.map(|p| (p, 0.0)), 10.0);
    add_moved(&mut arm, &plate, [10.0, 0.0, 0.0]);
    let mut part = empty();
    for k in 0..4 {
        let copy = turned(&arm, 90.0 * f64::from(k), 0.0);
        add_moved(&mut part, &copy, [-10.0, 0.0, 0.0]);
    }
    let c = mold::check("arms", &part, &Settings::default()).expect("the part checks");
    let found = c.report.findings.iter();
    let steps: Vec<_> = found.filter(|f| f.rule_id == "MOLD-WALL-UNIFORM").collect();
    assert_eq!(steps.len(), 1, "{steps:#?}");
    assert!(steps[0].what.contains("4 places"), "{}", steps[0].what);
    let measured = steps[0].why.measured.clone().unwrap_or_default();
    assert!(measured.starts_with("change 0.40 mm"), "{measured}");
}
