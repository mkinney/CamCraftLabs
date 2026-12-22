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
    // The cup gives four rows: the step that repeats at the 16 flutes, the inner wall across from
    // them, and two steps that go all the way round, in the floor and in the edge above it. The
    // issue's run at the old sampling gave 44 of them.
    assert_eq!(rows.len(), 4, "{rows:#?}");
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
    // The step of the bottom face goes round the axis: one row, not one for each spot of it.
    let bottom: Vec<_> = rows
        .iter()
        .filter(|(_, m)| m.faces.iter().all(|&id| b.faces[id].kind == "plane"))
        .collect();
    assert_eq!(bottom.len(), 1, "{bottom:#?}");
    let what = &bottom[0].0.what;
    assert!(what.contains("36 places, every 10.0 degrees"), "{what}");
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
    assert_eq!(want.len(), 4);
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
    assert_eq!(want.len(), 4);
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

/// The part `b` made `k` times larger about the origin, areas, radii and places too.
fn scale_part(b: &mut Brep, k: f64) {
    b.volume *= k.powi(3);
    for f in &mut b.faces {
        f.area *= k * k;
        f.radius = f.radius.map(|r| r * k);
        f.origin = f.origin.map(|o| o.map(|x| x * k));
        for v in &mut f.vertices {
            *v = v.map(|x| x * k);
        }
    }
    for e in &mut b.edges {
        for p in [&mut e.a, &mut e.b, &mut e.mid] {
            *p = p.map(|x| x * k);
        }
    }
}

/// The cup made `k` times larger, with its parting plane, as far as a check reads it.
fn scaled(k: f64) -> (Brep, Settings) {
    let mut b = check_cup().0.clone();
    scale_part(&mut b, k);
    let s = Settings {
        parting: Some(1.3 * k),
        ..settings()
    };
    (b, s)
}

/// The faces of every row of the check, the rows sorted by their faces (CamCraftLabs#1059
/// compares the rows by their faces: the measured millimetres come from where the samples fall,
/// and they move with the order of the triangles).
fn face_sets(c: &mold::Check) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = rows(c).into_iter().map(|r| r.1).collect();
    all.sort();
    all
}

/// A review of CamCraftLabs#977 found 24 rows on single flutes at 1.75 and 25 at 2.
#[test]
fn a_smaller_or_larger_cup_gives_the_same_rows() {
    let want = face_sets(&check_cup().1);
    for k in [0.85, 1.5, 1.75, 2.0, 3.0] {
        let (b, s) = scaled(k);
        let c = mold::check("cup", &b, &s).expect("the cup checks");
        assert_eq!(face_sets(&c), want, "{k} times: {:#?}", rows(&c));
        let flutes = rows(&c).into_iter().find(|r| r.1.len() == 16);
        assert!(flutes.expect("the flutes").0.contains("16 places"), "{k}");
    }
}

/// The order of the triangles says nothing about the shape. A review of CamCraftLabs#977 found 24
/// rows when only the triangles of face 62 (a flute) were in the reverse order.
#[test]
fn the_order_of_the_triangles_does_not_split_the_flutes() {
    let want = face_sets(&check_cup().1);
    for only in [Some(62), Some(2), None] {
        let mut b = check_cup().0.clone();
        for f in &mut b.faces {
            if only.is_none_or(|id| id == f.id) {
                f.triangles.reverse();
            }
        }
        let c = mold::check("cup", &b, &settings()).expect("the cup checks");
        assert_eq!(face_sets(&c), want, "{only:?} reversed: {:#?}", rows(&c));
    }
}

/// A deterministic shuffle with no dependency: Fisher-Yates driven by a linear congruential
/// generator (CamCraftLabs#1059).
fn shuffled<T>(v: &mut [T], seed: u64) {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    for i in (1..v.len()).rev() {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = (x >> 33) as usize % (i + 1);
        v.swap(i, j);
    }
}

/// The cup with its faces in another order (`turn` shuffles the faces themselves) and the
/// triangles of every face shuffled by a seed from `seed` (CamCraftLabs#1059).
fn reordered(turn: bool, seed: u64) -> Brep {
    let mut b = check_cup().0.clone();
    if turn {
        shuffled(&mut b.faces, seed);
    }
    for (n, f) in b.faces.iter_mut().enumerate() {
        let seed = seed ^ ((n as u64) + 1).wrapping_mul(0x9E3779B97F4A7C15);
        shuffled(&mut f.triangles, seed);
    }
    b
}

/// The order of the faces and of the triangles of each face says nothing about the shape
/// (CamCraftLabs#1059): shuffling the triangles of every face, reversing the order of the faces,
/// and shuffling both give the faces of every row of the stored cup.
#[test]
fn the_order_of_the_faces_and_their_triangles_does_not_split_the_rows() {
    let want = face_sets(&check_cup().1);
    assert_eq!(want.len(), 4);
    let mut orders: Vec<(String, Brep)> = vec![
        ("faces reversed".into(), {
            let mut b = check_cup().0.clone();
            b.faces.reverse();
            b
        }),
        (
            "faces and triangles shuffled, seed 9".into(),
            reordered(true, 9),
        ),
    ];
    for seed in 1..=4u64 {
        orders.push((
            format!("triangles shuffled, seed {seed}"),
            reordered(false, seed),
        ));
    }
    let bad: Vec<String> = std::thread::scope(|s| {
        let jobs: Vec<_> = orders
            .chunks(orders.len().div_ceil(4))
            .map(|part| {
                s.spawn(|| {
                    part.iter()
                        .filter_map(|(name, b)| {
                            let c = mold::check("cup", b, &settings()).expect("the cup checks");
                            (face_sets(&c) != want).then(|| format!("{name}: {:#?}", rows(&c)))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().expect("a reordered cup"))
            .collect()
    });
    assert!(bad.is_empty(), "{} failed: {bad:#?}", bad.len());
}

/// The sizes between the ones the reviews of CamCraftLabs#977 tried: the cup gives the same rows
/// from 0.85 to 2 (CamCraftLabs#1059).
#[test]
fn the_cup_gives_the_same_rows_at_the_sizes_between() {
    let want = face_sets(&check_cup().1);
    for k in [0.95, 1.1, 1.25, 1.9] {
        let (b, s) = scaled(k);
        let c = mold::check("cup", &b, &s).expect("the cup checks");
        assert_eq!(face_sets(&c), want, "{k} times: {:#?}", rows(&c));
        let flutes = rows(&c).into_iter().find(|r| r.1.len() == 16);
        assert!(flutes.expect("the flutes").0.contains("16 places"), "{k}");
    }
}

/// The orders of the triangles at the sizes where the reviews of CamCraftLabs#977 found a split
/// and the audit of CamCraftLabs#1059 found the flutes joined to the inner wall across from them
/// (CamCraftLabs#1059): the faces of every row stay, at 0.85, 1.75 and 2.
#[test]
fn the_orders_hold_at_the_sizes_that_failed() {
    let bad: Vec<String> = std::thread::scope(|s| {
        let jobs: Vec<_> = [0.85, 1.75, 2.0]
            .iter()
            .map(|k| {
                s.spawn(move || {
                    let (b0, st) = scaled(*k);
                    let want = face_sets(&mold::check("cup", &b0, &st).expect("the cup checks"));
                    let mut orders: Vec<(String, Brep)> = Vec::new();
                    for only in [Some(2), None] {
                        let mut b = check_cup().0.clone();
                        for f in &mut b.faces {
                            if only.is_none_or(|id| id == f.id) {
                                f.triangles.reverse();
                            }
                        }
                        orders.push((format!("{only:?} reversed at {k}"), b));
                    }
                    for seed in 1..=2u64 {
                        orders.push((
                            format!("shuffled, seed {seed} at {k}"),
                            reordered(false, seed),
                        ));
                    }
                    let mut bad = Vec::new();
                    for (name, mut b) in orders {
                        scale_part(&mut b, *k);
                        let c = mold::check("cup", &b, &st).expect("the cup checks");
                        if face_sets(&c) != want {
                            bad.push(format!("{name}: {:#?}", rows(&c)));
                        }
                    }
                    bad
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().expect("a scaled cup"))
            .collect()
    });
    assert!(bad.is_empty(), "{} failed: {bad:#?}", bad.len());
}
