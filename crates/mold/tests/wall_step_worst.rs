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

/// Ten arms of two thicknesses in turn about the pull axis (CamCraftLabs#1062): the equal steps of
/// each thickness are one row of five places every 72 degrees, with the faces of all five arms,
/// although every face of the step has ten copies and the step is not the same on all ten arms.
#[test]
fn ten_arms_of_two_thicknesses_give_a_row_each() {
    let empty = || Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let mut part = empty();
    for k in 0..10usize {
        let t = if k % 2 == 0 { 2.4 } else { 2.8 };
        let outline = [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.4, t],
            [2.0, 2.0],
            [0.0, 2.0],
        ];
        let mut arm = empty();
        let plate = prism(&outline.map(|p| (p, 0.0)), 10.0);
        add_moved(&mut arm, &plate, [20.0, 0.0, 0.0]);
        let copy = turned(&arm, 36.0 * k as f64, 0.0);
        add_moved(&mut part, &copy, [0.0, 0.0, 0.0]);
    }
    let c = mold::check("arms", &part, &Settings::default()).expect("the part checks");
    let rows: Vec<(&findings::Finding, &mold::check::Mark)> = c
        .report
        .findings
        .iter()
        .zip(&c.marks)
        .filter(|(f, _)| f.rule_id == "MOLD-WALL-UNIFORM")
        .collect();
    assert_eq!(rows.len(), 2, "{rows:#?}");
    // Each arm stands on eight faces in the order of the prism: the arm of a row is every face
    // turned by its 36 k degrees.
    let arms = |m: &mold::check::Mark| {
        let mut arms: Vec<usize> = m.faces.iter().map(|&f| f / 8).collect();
        arms.sort_unstable();
        arms.dedup();
        arms
    };
    let mut seen = std::collections::BTreeSet::new();
    for (f, m) in &rows {
        assert!(f.what.contains("5 places"), "{}", f.what);
        assert!(f.what.contains("every 72.0 degrees"), "{}", f.what);
        let mine = arms(m);
        // The five arms of one thickness, and the faces of all five of them in the row.
        assert_eq!(mine.len(), 5, "{mine:?}: {}", f.what);
        assert!(mine.iter().all(|&k| k % 2 == 0) || mine.iter().all(|&k| k % 2 == 1));
        assert!(seen.is_disjoint(&mine.iter().copied().collect()));
        seen.extend(mine.iter().copied());
        let measured = f.why.measured.clone().unwrap_or_default();
        match mine[0] % 2 {
            0 => assert!(measured.starts_with("change 0.40 mm"), "{measured}"),
            _ => assert!(measured.starts_with("change 0.80 mm"), "{measured}"),
        }
    }
    assert_eq!(seen.len(), 10, "{seen:?}");
}
