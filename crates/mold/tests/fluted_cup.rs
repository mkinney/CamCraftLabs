//! The fluted cup of CamCraftLabs#966 (16 flutes, 70 mm tall) is the repeated-feature part of
//! CamCraftLabs#967: the MOLD-WALL-UNIFORM findings of the cup are one row for the step that
//! repeats at the 16 flutes -- the worst value, the number of places and all the faces -- not
//! one row per flute, and the wall steps the 2.2 mm sampling of CamCraftLabs#967 reported on
//! the smooth flute surfaces are gone.
//! Provenance: our own test part (the issue's own script), SolidCraft 0.68.0 output read at
//! 0.1 mm deflection (data/mold/solidcraft/fluted_cup.{step,brep.json}).

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::{V, add};
use mold::Settings;

const RULE: &str = "MOLD-WALL-UNIFORM";

/// The cup as the issue checks it: pull +Z, parting plane at 1.3 mm, the default plastic (pp).
fn check_cup() -> (Brep, mold::Check) {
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
    // The cup gives nine rows: one for the step that repeats at the 16 flutes, six for the
    // places of the bottom face, which are not evenly spaced, and two for the transitions of the
    // inner wall. The issue's run at the old sampling gave 44 of them.
    assert_eq!(rows.len(), 9, "{rows:#?}");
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
    // The wall steps the coarse sampling reported on the smooth surfaces are gone (the issue's
    // 0.92 mm within 1.39 mm rows). A row on the inner cone face alone is the step of the flutes
    // seen from the inside, so its change is about theirs.
    for (f, m) in &rows {
        let cone_only = m.faces.len() == 1 && b.faces[m.faces[0]].kind == "cone";
        assert!(!cone_only || change(f) > 1.8, "{}", f.what);
    }
}

/// The part turned about Z by `turn` degrees, then moved by `by`.
fn moved(b: &Brep, by: V, turn: f64) -> Brep {
    let (sin, cos) = turn.to_radians().sin_cos();
    let dir = |v: V| [cos * v[0] - sin * v[1], sin * v[0] + cos * v[1], v[2]];
    let put = |v: &mut V| *v = add(dir(*v), by);
    let mut b = b.clone();
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(put);
        f.origin.iter_mut().for_each(put);
        f.normal = dir(f.normal);
        f.axis = f.axis.map(dir);
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(put);
    }
    b
}

/// The faces and the text of each row of the cup at another place.
fn rows_at(b: &Brep, by: V, turn: f64) -> Vec<(Vec<usize>, String)> {
    let s = Settings {
        pull: [0.0, 0.0, 1.0],
        parting: Some(1.3 + by[2]),
        ..Settings::default()
    };
    let c = mold::check("cup", &moved(b, by, turn), &s).expect("the cup checks");
    let all = c.report.findings.into_iter().zip(c.marks);
    let mut rows: Vec<_> = all
        .filter(|(f, _)| f.rule_id == RULE)
        .map(|(f, m)| (m.faces, f.what))
        .collect();
    rows.sort();
    rows
}

/// The review of CamCraftLabs#977: the cup moved 2 mm along X gave 24 rows, each flute on its own.
#[test]
fn the_rows_do_not_depend_on_where_the_cup_is() {
    let (b, _) = check_cup();
    let here = rows_at(&b, [0.0; 3], 0.0);
    for by in [[2.0, 0.0, 0.0], [0.3, 0.4, 0.7], [13.37, -7.7, 0.41]] {
        assert_eq!(rows_at(&b, by, 0.0), here, "moved by {by:?}");
    }
}

/// A turn changes the samples, so the other rows can differ; the flutes stay one row. The reviews
/// of CamCraftLabs#977 found each flute on its own at the first seven of these angles.
#[test]
fn the_flutes_are_one_row_when_the_cup_is_turned() {
    let (b, _) = check_cup();
    let turns = [3.0, 10.0, 18.0, 21.0, 45.0, 49.0, 60.0, 11.25];
    let one_row = |turn: f64| {
        let rows = rows_at(&b, [2.0, 0.0, 0.0], turn);
        let flutes = rows.iter().filter(|(f, _)| f.len() == 16);
        assert_eq!(flutes.count(), 1, "turned by {turn}: {rows:#?}");
    };
    std::thread::scope(|s| {
        for part in turns.chunks(2) {
            s.spawn(move || part.iter().copied().for_each(one_row));
        }
    });
}
