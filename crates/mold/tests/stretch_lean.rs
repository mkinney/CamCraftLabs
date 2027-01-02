//! A way out that is not quite square to the face at the opening, and steps too shallow to tell
//! from the mesh (CamCraftLabs#970, RESIN-STRETCH), each answer worked by hand.
//! Provenance: our own parts and sums.

mod common;
mod turned;

use common::data;
use findings::Severity;
use machinability::brep::Brep;
use mold::stretch::{Stretch, StretchSettings, stretch};
use turned::turned;

type P = [f64; 3];
const DOWN: P = [0.0, 0.0, -1.0];
const UP: P = [0.0, 0.0, 1.0];

fn check(b: &Brep, out: P) -> Stretch {
    let rules = mold::rules::rules().expect("rules");
    let s = StretchSettings {
        out,
        silicone: None,
        backing: None,
        board: true,
    };
    stretch(&rules, b, &s).expect("stretch")
}

fn stored(name: &str) -> Brep {
    machinability::reader::load(&data(name)).expect("part")
}

/// Both parts as one, the faces of `b` numbered on from those of `a`.
fn both(mut a: Brep, b: Brep) -> Brep {
    let first = a.faces.len();
    a.faces.extend(b.faces.into_iter().map(|mut f| {
        f.id += first;
        f
    }));
    a
}

fn assert_free(s: &Stretch, label: &str) {
    assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
    assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
}

fn assert_one(s: &Stretch, pct: f64, by: f64, label: &str) {
    assert_eq!(s.necks.len(), 1, "{label}: {:?}", s.necks);
    let got = s.necks[0].stretch_pct;
    assert!((got - pct).abs() <= by, "{label}: {got}, not {pct}");
    assert!(!s.necks[0].faces.is_empty(), "{label}: {:?}", s.necks);
    assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
}

const CYLINDER: [(f64, f64); 4] = [(0.0, 0.0), (20.0, 0.0), (20.0, 30.0), (0.0, 30.0)];

/// Leans up to what a direction typed with two decimals is off.
const LEANS: [f64; 5] = [0.0003, 0.001, 0.002, 0.005, 0.0087];

#[test]
fn a_plain_cylinder_has_no_undercut_when_its_way_out_leans_a_little() {
    let b = turned(&CYLINDER, |p| p);
    // Over 30 mm the side itself leans by 0.12 mm at 0.004: from there on it is an undercut, and
    // a loop passes it with no stretch.
    for lean in LEANS {
        for z in [-1.0, 1.0] {
            for out in [[lean, 0.0, z], [0.0, -lean, z], [lean * 0.7, lean * 0.7, z]] {
                let s = check(&b, out);
                let label = format!("{out:?}");
                if lean < 0.004 {
                    assert_free(&s, &label);
                }
                assert!(s.necks.len() <= 1, "{label}: {:?}", s.necks);
                assert!(
                    s.necks.iter().all(|n| n.stretch_pct < 0.5),
                    "{label}: {s:?}"
                );
                assert!(s.not_measured.is_empty(), "{label}: {s:?}");
            }
        }
    }
}

#[test]
fn a_tilted_cylinder_takes_a_direction_rounded_to_two_or_three_decimals() {
    for (degrees, out) in [
        (20.0f64, [0.34, 0.0, 0.94]),
        (20.0, [0.342, 0.0, 0.94]),
        (25.0, [-0.423, 0.0, -0.906]),
        (25.0, [-0.42, 0.0, -0.91]),
    ] {
        let (s, c) = degrees.to_radians().sin_cos();
        let b = turned(&CYLINDER, |p| {
            [c * p[0] + s * p[2], p[1], c * p[2] - s * p[0]]
        });
        let got = check(&b, out);
        let most = got.necks.iter().map(|n| n.stretch_pct).fold(0.0, f64::max);
        assert!(most < 0.5, "{degrees}, {out:?}: {:?}", got.necks);
        assert!(got.not_measured.is_empty(), "{degrees}, {out:?}: {got:?}");
    }
}

#[test]
fn the_grooved_ring_keeps_its_quarter_when_the_way_out_leans() {
    let b = stored("examples/grooved-ring.brep.json");
    for lean in LEANS {
        for z in [-1.0, 1.0] {
            for out in [[lean, 0.0, z], [0.0, -lean, z]] {
                let mut s = check(&b, out);
                // From 0.004 on the 30 mm side leans by more than 0.12 mm: a note of its own.
                s.necks.retain(|n| lean < 0.004 || n.stretch_pct > 0.01);
                assert_one(&s, 25.0, 0.5, &format!("{out:?}"));
                // The side above or below it (F1, F5) is then on the groove's undercut too.
                let mut faces = s.necks[0].faces.clone();
                faces.retain(|f| lean < 0.004 || ![1, 5].contains(f));
                assert_eq!(faces, [0, 3, 4], "{out:?}");
            }
        }
    }
}

#[test]
fn one_groove_is_told_once_whatever_the_last_digit_is() {
    // The groove is found alone and with what it joins, with equal stretches but for rounding. How
    // a build reads the last digit of a number must not decide which one is told first.
    let b = stored("examples/grooved-ring.brep.json");
    for ulps in [-8i32, -4, 0, 4, 8] {
        let mut near = b.clone();
        for p in near.faces.iter_mut().flat_map(|f| &mut f.vertices) {
            *p = p.map(|x| x * (1.0 + f64::from(ulps) * f64::EPSILON));
        }
        for lean in [0.005, 0.0087] {
            for z in [-1.0, 1.0] {
                for out in [[lean, 0.0, z], [0.0, -lean, z]] {
                    let mut s = check(&near, out);
                    s.necks.retain(|n| n.stretch_pct > 0.01);
                    assert_one(&s, 25.0, 0.5, &format!("{ulps}, {out:?}"));
                }
            }
        }
    }
}

#[test]
fn an_undercut_that_runs_to_the_opening_keeps_its_stretch() {
    // A foot of 20 mm radius, then a post of 16 mm radius up to the opening: the post is a neck to
    // its very end, and the last sliver of its end face must not count. 20 / 16 - 1 = 25 %.
    let o = [
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 10.0),
        (16.0, 10.0),
        (16.0, 30.0),
        (0.0, 30.0),
    ];
    let b = turned(&o, |p| p);
    for lean in LEANS {
        assert_one(&check(&b, [lean, 0.0, 1.0]), 25.0, 0.5, &format!("{lean}"));
    }
}

#[test]
fn two_feet_on_one_plane_are_both_at_the_opening() {
    // Two posts under one plate, 60 mm apart: with a lean of 0.005 one foot is 0.3 mm behind the
    // other.
    let post = |x: f64| {
        let o = [(0.0, 0.0), (5.0, 0.0), (5.0, 20.0), (0.0, 20.0)];
        turned(&o, move |p| [p[0] + x, p[1], p[2]])
    };
    let plate = turned(
        &[(0.0, 20.0), (50.0, 20.0), (50.0, 25.0), (0.0, 25.0)],
        |p| [p[0] + 30.0, p[1], p[2]],
    );
    let b = both(both(post(0.0), post(60.0)), plate);
    let straight = check(&b, DOWN);
    for lean in [0.001, 0.002, 0.005] {
        let s = check(&b, [lean, 0.0, -1.0]);
        assert_eq!(s.necks.len(), straight.necks.len(), "{lean}: {:?}", s.necks);
        for (n, m) in s.necks.iter().zip(&straight.necks) {
            let off = n.stretch_pct / m.stretch_pct - 1.0;
            assert!(off.abs() < 0.01, "{lean}: {n:?}, not {m:?}");
        }
    }
}

#[test]
fn a_real_undercut_close_to_the_opening_is_not_lost() {
    // The rounded edge of the cup lies in the last millimeter.
    let cup = stored("examples/fluted-cup.brep.json");
    for lean in [0.0, 0.001, 0.002] {
        let s = check(&cup, [lean, 0.0, -1.0]);
        let most = s.necks.iter().map(|n| n.stretch_pct).fold(0.0, f64::max);
        assert!((most - 3.3).abs() < 0.3, "{lean}: {:?}", s.necks);
    }
    // A disc of 40 mm radius on a boss 0.5 mm high and of 20 mm radius: silicone runs under it.
    let o = [
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 0.5),
        (40.0, 0.5),
        (40.0, 6.0),
        (0.0, 6.0),
    ];
    let b = turned(&o, |p| p);
    for lean in [0.0, 0.001, 0.002] {
        let s = check(&b, [lean, 0.0, -1.0]);
        assert_one(&s, 100.0, 1.0, &format!("boss, {lean}"));
    }
}

#[test]
fn a_drafted_side_at_the_opening_is_no_undercut() {
    // Stored plates pulled along +X: the side at the opening has draft, so it leans by 0.1 mm.
    // A way out that leans as well makes it a little more.
    for name in ["parts/clean.brep.json", "make/draft-tormach.part.brep.json"] {
        for out in [[1.0, 0.0, 0.0], [1.0, 0.002, -0.002]] {
            let s = check(&stored(name), out);
            let label = format!("{name}, {out:?}: {:?}", s.necks);
            assert!(s.necks.iter().all(|n| n.stretch_pct < 1.0), "{label}");
        }
    }
}

#[test]
fn a_face_just_behind_the_opening_stays_where_it_is() {
    // The rib ends 0.1 mm behind the wall that reaches the opening. In that last bit the loop goes
    // round the wall alone, 2 x (40 + 2) mm: 2 x (60 + 40) / 84 - 1 = 138.1 %, and the wall is on it.
    let s = check(&stored("test-parts/gusset_wall.brep.json"), UP);
    assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
    let n = &s.necks[0];
    assert!((n.stretch_pct - 138.1).abs() < 0.1, "{n:?}");
    assert_eq!(
        (&n.faces, &s.not_measured),
        (&vec![6, 7, 8, 9, 10], &vec![6])
    );
}

#[test]
fn a_straight_pocket_holds_nothing_when_the_way_out_leans_a_little() {
    // The pocket opens away from the opening of the mold, so its core of silicone leaves freely.
    // The lean moves its 12 mm deep walls by 0.02 mm.
    let block = stored("examples/blind-pocket.brep.json");
    for out in [[0.0, 0.0, 1.0], [0.0, 0.002, 1.0], [0.002, -0.002, 1.0]] {
        assert_free(&check(&block, out), &format!("{out:?}"));
    }
}

/// A post of 20 mm radius and 30 mm tall that is `by` mm smaller below 15 mm.
fn stepped(by: f64) -> Brep {
    let o = [
        (0.0, 0.0),
        (20.0 - by, 0.0),
        (20.0 - by, 15.0),
        (20.0, 15.0),
        (20.0, 30.0),
        (0.0, 30.0),
    ];
    turned(&o, |p| p)
}

#[test]
fn a_very_shallow_step_on_the_outside_is_no_costly_finding() {
    for by in [0.005, 0.01, 0.02, 0.05, 0.1] {
        for out in [DOWN, [0.0003, 0.0, -1.0]] {
            assert_free(&check(&stepped(by), out), &format!("{by}, {out:?}"));
        }
        // The same as a groove.
        let r = 20.0 - by;
        let o = [
            (0.0, 0.0),
            (20.0, 0.0),
            (20.0, 11.0),
            (r, 11.0),
            (r, 19.0),
            (20.0, 19.0),
            (20.0, 30.0),
            (0.0, 30.0),
        ];
        for out in [DOWN, UP] {
            assert_free(&check(&turned(&o, |p| p), out), &format!("groove {by}"));
        }
    }
    // From 0.13 mm on it is an undercut with a number, and a note.
    for by in [0.13, 0.2, 0.5, 2.0] {
        let s = check(&stepped(by), DOWN);
        assert_one(&s, by / (20.0 - by) * 100.0, 0.01, &format!("{by}"));
        assert_eq!(s.report.findings[0].severity, Severity::Note, "{by}");
    }
}

#[test]
fn a_shallow_step_in_a_bore_is_still_said_to_be_not_measured() {
    // The step is not on the outside, so the rule for shallow steps outside does not take it.
    for by in [0.05, 0.1, 0.5] {
        let o = [
            (10.0, 0.0),
            (20.0, 0.0),
            (20.0, 30.0),
            (10.0 + by, 30.0),
            (10.0 + by, 15.0),
            (10.0, 15.0),
        ];
        let s = check(&turned(&o, |p| p), UP);
        assert!(s.necks.is_empty(), "{by}: {:?}", s.necks);
        assert!(s.not_measured.contains(&4), "{by}: {:?}", s.not_measured);
    }
}

#[test]
fn the_output_says_what_the_least_stretch_covers() {
    let ring = data("examples/grooved-ring.brep.json");
    let text = mold::stretch_cli::run(&[ring]).expect("text");
    for want in [
        "straight off",
        "peeled off over one side",
        "square to the face at the opening",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    let s = check(&stored("examples/grooved-ring.brep.json"), DOWN);
    let what = &s.report.findings[0].what;
    assert!(what.contains("straight off"), "{what}");
}
