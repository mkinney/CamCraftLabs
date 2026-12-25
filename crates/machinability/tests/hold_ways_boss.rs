//! The vise pair and the size of its contact (CamCraftLabs#1084): a plate that stands on its end is
//! gripped by its sides, not by the top of a small boss, although the boss needs the smaller
//! opening; and the words of the advice beside a vise or a grip that is only just too small.

mod common;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot};
use machinability::plan::{Hold, hold, hold_before};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze, reader, shop};

const RIGHT: V = [1.0, 0.0, 0.0];
const ENDS: [V; 2] = [RIGHT, [-1.0, 0.0, 0.0]];
const Y: V = [0.0, 1.0, 0.0];
const Z: V = [0.0, 0.0, 1.0];

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn from(b: &Brep, directions: &[V], vise_width: f64) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        vise_width,
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
}

fn ids(a: &Analysis, i: usize) -> Vec<&str> {
    a.hold_ways[i].iter().map(|w| w.id.as_str()).collect()
}

fn has(a: &Analysis, rule: &str) -> bool {
    a.report.findings.iter().any(|f| f.rule_id == rule)
}

/// The same part with its faces written in another order: face `k` becomes `order[k]`.
fn reordered(b: &Brep, order: &[usize]) -> Brep {
    let mut b = b.clone();
    b.faces.iter_mut().for_each(|f| f.id = order[f.id]);
    b.faces.sort_by_key(|f| f.id);
    for e in &mut b.edges {
        e.faces.iter_mut().for_each(|f| *f = order[*f]);
    }
    b
}

/// The normals of the two gripped faces lie along `along`.
fn gripped_along(b: &Brep, h: &Hold, along: V) -> bool {
    let (Hold::Vise { faces } | Hold::WideVise { faces, .. }) = h else {
        return false;
    };
    let mut normals = faces.iter().map(|f| b.faces[*f].normal);
    normals.all(|n| dot(n, along).abs() > 0.999)
}

#[test]
fn stored_parts_on_their_ends_are_gripped_by_their_long_sides() {
    let a = from(&part("machinability_demo"), &ENDS, 101.6);
    assert_eq!(a.setup_plan.len(), 2);
    for (p, ways) in a.setup_plan.iter().zip(&a.hold_ways) {
        assert_eq!(p.hold, Hold::Vise { faces: [1, 3] }, "{}", p.side);
        let why = &ways[0].reason;
        assert!(why.contains("(1 and 3) 80.0 mm apart"), "{why}");
        assert!(why.contains("30.0 x 120.0 mm"), "{why}");
    }
    let b = part("loft_boss");
    let a = from(&b, &ENDS, 101.6);
    for p in &a.setup_plan {
        assert!(gripped_along(&b, &p.hold, Y), "{}: {:?}", p.side, p.hold);
    }
}

/// The plate of the review, 100 x 60 x 15 with a 6 x 6 boss 10 high and a pocket in the right end,
/// and others, each with its faces in four orders.
#[test]
fn a_plate_with_a_boss_is_gripped_by_its_sides_in_the_end_setup() {
    let plates = [
        (100.0, 60.0, 15.0),
        (100.0, 60.0, 10.0),
        (80.0, 40.0, 15.0),
        (140.0, 90.0, 20.0),
    ];
    for plate in plates {
        for boss in [6.0, 10.0, 16.0, 25.0] {
            let b = shapes::bossed(plate, (boss, 10.0));
            let n = b.faces.len();
            let orders: [Vec<usize>; 4] = [
                (0..n).collect(),
                (0..n).rev().collect(),
                (0..n).map(|k| (k + n / 2) % n).collect(),
                (0..n).map(|k| k ^ 1).map(|k| k.min(n - 1)).collect(),
            ];
            for (i, order) in orders.iter().enumerate() {
                let b = reordered(&b, order);
                let a = from(&b, &six_axes(), 101.6);
                let at = a.setup_plan.iter().position(|p| p.side == "right");
                let at = at.expect("the end pocket");
                let what = format!("{plate:?} boss {boss} order {i}: {}", a.setup_plan_text);
                assert!(gripped_along(&b, &a.setup_plan[at].hold, Y), "{what}");
                let why = &a.hold_ways[at][0].reason;
                let apart = format!("{:.1} mm apart", plate.1);
                assert!(why.contains(&apart), "{what}: {why}");
                assert!(!has(&a, "MACH-HOLD"), "{what}");
            }
        }
    }
}

/// The small boss does not come back when the vise is too small for the sides, or when a later
/// setup cuts them: the line says what is missing.
#[test]
fn a_small_boss_is_no_way_out() {
    let b = shapes::bossed((150.0, 120.0, 15.0), (6.0, 10.0));
    let long = b
        .faces
        .iter()
        .filter(|f| f.normal[1].abs() > 0.999 && f.area > 1000.0);
    let sides: Vec<usize> = long.map(|f| f.id).collect();
    assert_eq!(sides.len(), 2);
    let wide = hold(&b, &Mesh::from_brep(&b), RIGHT, &[], 3.0, 101.6);
    assert!(
        matches!(wide, Hold::WideVise { gap, .. } if (gap - 120.0).abs() < 1e-6),
        "{wide:?}"
    );
    let first = hold_before(&b, &Mesh::from_brep(&b), RIGHT, (&[], &sides), 3.0, 101.6);
    // The 120 mm pair is wider than the vise, but the outline still finds two sides for the jaws
    // within it, so the stock holds this setup with this vise, as the advice says
    // (CamCraftLabs#1264): the plan and the advice give one answer.
    assert_eq!(first, Hold::Stock);
    // No soft jaws on the boss either, and the clamps name the sides.
    let a = from(&part("machinability_demo"), &six_axes()[2..], 101.6);
    for (i, p) in a.setup_plan.iter().enumerate().skip(2) {
        let wide = matches!(p.hold, Hold::WideVise { faces: [2, 4], .. });
        assert!(wide, "{}: {:?}", p.side, p.hold);
        assert!(!ids(&a, i).contains(&"soft_jaws"), "{:?}", ids(&a, i));
    }
    // MACH-HOLD keeps its meaning: with the sides cut in this setup, the boss is still a pair.
    let left = hold(&b, &Mesh::from_brep(&b), RIGHT, &sides, 3.0, 101.6);
    assert!(gripped_along(&b, &left, Z), "{left:?}");
}

/// A boss nearly as wide as the plate is no small one: the smallest opening is right there.
#[test]
fn a_boss_nearly_as_wide_as_the_plate_is_gripped() {
    let b = shapes::bossed((100.0, 60.0, 15.0), (50.0, 10.0));
    let held = hold(&b, &Mesh::from_brep(&b), RIGHT, &[], 3.0, 101.6);
    assert!(gripped_along(&b, &held, Z), "{held:?}");
}

/// Both setups need a 60 mm opening and no way of the table fits: the report gives the line of the
/// plan.
#[test]
fn the_report_says_what_is_missing_when_there_is_no_way() {
    let a = from(&part("round_bar"), &ENDS, 40.0);
    assert!(a.hold_ways.iter().all(Vec::is_empty), "{:?}", a.hold_ways);
    let report = shop::report(&a, &shop::face_numbers(&a)).to_markdown();
    assert!(report.contains("## How to hold"), "{report}");
    for side in ["right", "left"] {
        let line = "held by its parallel faces it needs a vise that opens to 60.0 mm";
        assert!(report.contains(&format!("- {side}: {line}")), "{report}");
    }
}

/// MACH-THIN-PART says that the disc is too thin to grip: no V jaws, no chuck.
#[test]
fn a_disc_that_is_too_thin_to_grip_gets_no_chuck() {
    for (thick, thin) in [(2.99, true), (2.9995, true), (3.0, false)] {
        let a = from(&shapes::disc(30.0, thick), &[Z], 101.6);
        assert_eq!(has(&a, "MACH-THIN-PART"), thin, "{thick}");
        for way in ["chuck_collet", "v_jaw"] {
            assert_eq!(ids(&a, 0).contains(&way), !thin, "{thick}: {way}");
        }
        assert!(!has(&a, "MACH-HOLD"), "{thick}");
        assert!(!a.hold_ways[0].is_empty(), "{thick}");
    }
}

/// A size and the vise that it is compared with never read as the same number.
#[test]
fn a_size_just_over_the_vise_has_enough_digits() {
    let b = part("low_plate");
    let cases = [
        (40.0, ["50.0 mm across", "more than a 40.0 mm vise"]),
        (49.99, ["50.00 mm across", "more than a 49.99 mm vise"]),
        (49.999, ["50.000 mm across", "more than a 49.999 mm vise"]),
        // Its 80 mm stick out of these jaws by a hair.
        (79.98, ["80.00 mm long", "79.98 mm jaws"]),
    ];
    for (vise, want) in cases {
        let a = from(&b, &[Z], vise);
        let why = &a.hold_ways[0][0].reason;
        assert!(want.iter().all(|w| why.contains(w)), "{vise}: {why}");
    }
}

/// The two bosses of the audit (CamCraftLabs#1202): the jaws close on the top of one D8 boss, 8 mm of
/// a part that stands 40 mm tall. The other boss counts with it in the choice of the pair, but the
/// jaws touch only one of them: the reason says to check that the part cannot tip, from both sides.
#[test]
fn two_bosses_are_named_as_a_small_grip() {
    let b = reader::load(&data("../mold/test-parts/boss_pair_far.brep.json")).expect("load");
    let a = from(&b, &[Y, [0.0, -1.0, 0.0]], 101.6);
    assert_eq!(a.setup_plan.len(), 2);
    for (p, ways) in a.setup_plan.iter().zip(&a.hold_ways) {
        assert!(
            matches!(p.hold, Hold::Vise { .. }),
            "{}: {:?}",
            p.side,
            p.hold
        );
        let why = &ways[0].reason;
        assert!(
            why.contains("the jaws touch only 8.0 mm of a part that stands 40.0 mm tall: check that it cannot tip"),
            "{}: {why}",
            p.side
        );
    }
}

/// The wall part of CamCraftLabs#1262, solid boss: a plate with a wall and a boss along one end.
/// The sides of the block are an L-shaped rim that fills a fifth of its box; the firm pair gives
/// way to the underside and the top of the wall, which fill their box better and have more contact,
/// from both ends.
#[test]
fn a_wall_part_is_held_by_its_underside_and_the_top_of_its_wall() {
    let b = reader::load(&data("../mold/test-parts/boss_wall_solid.brep.json")).expect("load");
    for d in [Y, [0.0, -1.0, 0.0]] {
        let a = from(&b, &[d], 101.6);
        let p = &a.setup_plan[0];
        assert_eq!(p.hold, Hold::Vise { faces: [0, 8] }, "{d:?}: {:?}", p.hold);
        let why = &a.hold_ways[0][0].reason;
        assert!(why.contains("(0 and 8) 12.0 mm apart"), "{d:?}: {why}");
        assert!(why.contains("166.5 mm"), "{d:?}: {why}");
        assert!(why.contains("60.0 x 9.0 mm"), "{d:?}: {why}");
        // The contact of the two faces reaches over 1/5 of the height: no words about tipping.
        assert!(!why.contains("cannot tip"), "{d:?}: {why}");
    }
}

/// The same part with a hole through the boss (CamCraftLabs#1262): the top of the wall reaches a
/// little less, under the fifth of the height, so the reason also says to check that the part
/// cannot tip, from both ends.
#[test]
fn a_cored_wall_part_is_held_the_same_way_and_warns_of_tipping() {
    let b = reader::load(&data("../mold/test-parts/boss_wall_cored.brep.json")).expect("load");
    for d in [Y, [0.0, -1.0, 0.0]] {
        let a = from(&b, &[d], 101.6);
        let p = &a.setup_plan[0];
        assert_eq!(p.hold, Hold::Vise { faces: [0, 8] }, "{d:?}: {:?}", p.hold);
        let why = &a.hold_ways[0][0].reason;
        assert!(why.contains("(0 and 8) 12.0 mm apart"), "{d:?}: {why}");
        assert!(why.contains("68.8 mm"), "{d:?}: {why}");
        assert!(why.contains("30.0 x 7.7 mm"), "{d:?}: {why}");
        assert!(
            why.contains("the jaws touch only 7.7 mm of a part that stands 40.0 mm tall: check that it cannot tip"),
            "{d:?}: {why}"
        );
    }
}
