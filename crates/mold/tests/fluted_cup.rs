//! The fluted cup of CamCraftLabs#966 (16 flutes, 70 mm tall) is the repeated-feature part of
//! CamCraftLabs#967: the MOLD-WALL-UNIFORM findings of the cup are one row for the step that
//! repeats at the 16 flutes -- the worst value, the number of places and all the faces -- not
//! one row per flute, and the wall steps the 2.2 mm sampling of CamCraftLabs#967 reported on
//! the smooth flute surfaces are gone.
//! Provenance: our own test part (the issue's own script), SolidCraft 0.68.0 output read at
//! 0.1 mm deflection (data/mold/solidcraft/fluted_cup.{step,brep.json}).

mod common;
#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;

use common::data;
use machinability::brep::Brep;
use mold::Settings;
use ribbed_plate::{add_moved, turned};
use std::sync::OnceLock;

const RULE: &str = "MOLD-WALL-UNIFORM";

/// The cup as the issue checks it: pull +Z, parting plane at 1.3 mm, the default plastic (pp).
fn settings() -> Settings {
    Settings {
        pull: [0.0, 0.0, 1.0],
        parting: Some(1.3),
        ..Settings::default()
    }
}

fn check_cup() -> &'static (Brep, mold::Check) {
    static CUP: OnceLock<(Brep, mold::Check)> = OnceLock::new();
    CUP.get_or_init(|| {
        let path = data("solidcraft/fluted_cup.brep.json");
        let b = machinability::reader::load(&path).expect("the cup B-rep reads");
        let c = mold::check_file(&path, &settings()).expect("the cup checks");
        (b, c)
    })
}

/// The change of one row's measured text: "change 2.24 mm within 2.99 mm".
fn change(f: &findings::Finding) -> f64 {
    let measured = f.why.measured.clone().unwrap_or_default();
    measured
        .strip_prefix("change ")
        .and_then(|s| s.split(" mm within").next())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("no change in {measured:?}"))
}

#[test]
fn the_flutes_give_one_row_not_one_per_flute() {
    let (b, c) = check_cup();
    let rows: Vec<(&findings::Finding, &mold::check::Mark)> = c
        .report
        .findings
        .iter()
        .zip(&c.marks)
        .filter(|(f, _)| f.rule_id == RULE)
        .collect();
    // The cup gives eight rows: one for the step that repeats at the 16 flutes, six for the
    // places of the bottom face, which are not evenly spaced, and one for the steepest
    // transition of the inner wall. The issue's run at the old sampling gave 44 of them.
    assert_eq!(rows.len(), 8, "{rows:#?}");
    // The 16 flutes: one row, the worst value, the number of places and all the faces.
    let (flute, mark) = *rows
        .iter()
        .find(|(_, m)| m.faces.len() == 16)
        .expect("one row for the 16 flutes");
    assert!(flute.what.contains("16 places"), "{}", flute.what);
    assert!(flute.what.contains("every 22.5 degrees"), "{}", flute.what);
    let ch = change(flute);
    assert!((1.8..2.6).contains(&ch), "worst change {ch}");
    // The 16 places are the 16 flute faces: cylinders of the flute radius (7.5 mm).
    for &id in &mark.faces {
        let f = &b.faces[id];
        assert_eq!(f.kind, "cylinder", "F{id}: {}", f.kind);
        assert!(
            f.radius.is_some_and(|r| (r - 7.5).abs() < 0.01),
            "F{id}: radius {:?}",
            f.radius
        );
    }
    // The bottom face's places are not evenly spaced, so each keeps its row and its location.
    let bottom: Vec<_> = rows
        .iter()
        .filter(|(_, m)| m.faces.iter().all(|&id| b.faces[id].kind == "plane"))
        .collect();
    assert_eq!(bottom.len(), 6, "{bottom:#?}");
    for (f, _) in bottom {
        assert!(!f.what.contains("places"), "{}", f.what);
    }
    // The wall steps the coarse sampling reported on the smooth flute surfaces are gone: no
    // row stands on the inner cone face alone (the issue's 0.92 mm within 1.39 mm rows).
    for (f, m) in &rows {
        let cone_only = m.faces.len() == 1 && b.faces[m.faces[0]].kind == "cone";
        assert!(!cone_only, "{} stands on one cone face", f.what);
    }
}

/// The rows of the rule: the text and the faces of each.
fn rows(c: &mold::Check) -> Vec<(String, Vec<usize>)> {
    let all = c.report.findings.iter().zip(&c.marks);
    all.filter(|(f, _)| f.rule_id == RULE)
        .map(|(f, m)| (f.what.clone(), m.faces.clone()))
        .collect()
}

/// The cup of `check_cup` moved by `by`.
fn moved(by: [f64; 3]) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    add_moved(&mut b, &check_cup().0, by);
    b
}

/// The cup in another place gives the text and the faces of every row again.
fn same_rows(b: &Brep) {
    let c = mold::check("cup", b, &settings()).expect("the cup checks");
    let want = rows(&check_cup().1);
    assert_eq!(want.len(), 8);
    assert_eq!(rows(&c), want);
}

#[test]
fn the_rows_stay_when_the_cup_moves_along_x() {
    same_rows(&moved([2.0, 0.0, 0.0]));
}

#[test]
fn the_rows_stay_when_the_cup_moves_across() {
    same_rows(&moved([0.7, -1.3, 0.0]));
}

/// Moved along the pull too, with the parting plane.
#[test]
fn the_rows_stay_when_the_cup_moves_in_all_directions() {
    for by in [[0.3, 0.4, 0.7], [13.37, -7.7, 0.41]] {
        let s = Settings {
            parting: Some(1.3 + by[2]),
            ..settings()
        };
        let c = mold::check("cup", &moved(by), &s).expect("the cup checks");
        assert_eq!(rows(&c), rows(&check_cup().1), "moved by {by:?}");
    }
}

/// The cup turned about the pull by each of these angles (degrees) gives the same rows.
fn same_rows_turned(angles: &[f64]) {
    let want = rows(&check_cup().1);
    assert_eq!(want.len(), 8);
    let wrong = |deg: &f64| {
        let part = turned(&check_cup().0, *deg, 0.0);
        let c = mold::check("cup", &part, &settings()).expect("the cup checks");
        let got = rows(&c);
        (got != want).then(|| format!("{deg} degrees: {} rows {got:?}", got.len()))
    };
    let bad: Vec<String> = std::thread::scope(|s| {
        let jobs: Vec<_> = angles
            .chunks(angles.len().div_ceil(4))
            .map(|part| s.spawn(|| part.iter().filter_map(wrong).collect::<Vec<_>>()))
            .collect();
        let done = jobs.into_iter().map(|j| j.join().expect("a turned cup"));
        done.flatten().collect()
    });
    assert!(bad.is_empty(), "{} failed: {bad:#?}", bad.len());
}

/// Every 2 degrees over 180 degrees. A review of CamCraftLabs#977 found 24 of 180 angles where an
/// earlier fix gave each flute its own row. A debug build needs over a minute for it, so only a
/// release build runs it (or `--include-ignored`); the angles below run in both.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow in a debug build")]
fn the_rows_stay_when_the_cup_turns_by_steps_of_two_degrees() {
    let angles: Vec<f64> = (1..=90).map(|k| f64::from(k) * 2.0).collect();
    same_rows_turned(&angles);
}

/// The other angles that failed in the reviews of CamCraftLabs#977, and half of a flute's gap.
#[test]
fn the_rows_stay_at_the_angles_that_failed_before() {
    same_rows_turned(&[3.0, 5.0, 21.0, 41.0, 45.0, 49.0, 69.0, 11.25]);
}
