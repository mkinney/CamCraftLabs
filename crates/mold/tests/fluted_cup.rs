//! The fluted cup of CamCraftLabs#966 (16 flutes, 70 mm tall) is the repeated-feature part of
//! CamCraftLabs#967: the MOLD-WALL-UNIFORM findings of the cup are one row for the step that
//! repeats at the 16 flutes -- the worst value, the number of places and all the faces -- not
//! one row per flute, and the wall steps the 2.2 mm sampling of CamCraftLabs#967 reported on
//! the smooth flute surfaces are gone.
//! Provenance: our own test part (the issue's own script), SolidCraft 0.68.0 output read at
//! 0.1 mm deflection (data/mold/solidcraft/fluted_cup.{step,brep.json}).

mod common;

use common::data;
use mold::Settings;

const RULE: &str = "MOLD-WALL-UNIFORM";

/// The cup as the issue checks it: pull +Z, parting plane at 1.3 mm, the default plastic (pp).
fn check_cup() -> (machinability::brep::Brep, mold::Check) {
    let path = data("solidcraft/fluted_cup.brep.json");
    let b = machinability::reader::load(&path).expect("the cup B-rep reads");
    let s = Settings {
        pull: [0.0, 0.0, 1.0],
        parting: Some(1.3),
        ..Settings::default()
    };
    let c = mold::check_file(&path, &s).expect("the cup checks");
    (b, c)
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
