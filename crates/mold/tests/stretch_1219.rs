//! The way out that leans a little, the recess the board closes and the sealed hollow
//! (CamCraftLabs#1219, RESIN-STRETCH), each answer worked by hand.
//! Provenance: our own parts and sums.

mod block_parts;
mod common;
mod turned;

use block_parts::blocks;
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
    };
    stretch(&rules, b, &s).expect("stretch")
}

fn stored(name: &str) -> Brep {
    machinability::reader::load(&data(name)).expect("part")
}

fn assert_one(s: &Stretch, pct: f64, by: f64, label: &str) {
    assert!(
        s.square,
        "{label}: the way out is not square to a flat face"
    );
    assert_eq!(s.necks.len(), 1, "{label}: {:?}", s.necks);
    let got = s.necks[0].stretch_pct;
    assert!((got - pct).abs() <= by, "{label}: {got}, not {pct}");
    assert!(!s.necks[0].faces.is_empty(), "{label}: {:?}", s.necks);
    assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
}

fn assert_free(s: &Stretch, label: &str) {
    assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
    assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
    assert!(s.report.findings.is_empty(), "{label}: {:?}", s.report);
}

/// The stored wall of CamCraftLabs#970: one undercut 40 mm deep, 2 x (20 + 40) against
/// 2 x (60 + 40) mm: 66.7 %.
fn wall_uniform() -> Brep {
    stored("parts/wall_uniform.brep.json")
}

/// An L block: 60 x 40 x 10 mm, with a 20 x 40 mm block up to 30 mm on its left end. The same
/// 66.7 % over the wall above the ledge.
fn l_block() -> Brep {
    blocks(&[
        (true, [0.0, 0.0, 0.0], [60.0, 40.0, 10.0]),
        (true, [0.0, 0.0, 10.0], [20.0, 40.0, 30.0]),
    ])
}

/// A mug of 33 mm radius and 80 mm tall with a recess of 28 mm radius and 2 mm deep in the base:
/// the board closes the recess, so no silicone lies in it.
fn mug() -> Brep {
    turned(
        &[
            (0.0, 2.0),
            (28.0, 2.0),
            (28.0, 0.0),
            (33.0, 0.0),
            (33.0, 80.0),
            (0.0, 80.0),
        ],
        |p| p,
    )
}

/// A cylinder of 20 mm radius and 30 mm tall with a closed hollow of 8 mm radius from 10 to
/// 20 mm: no silicone can get into the hollow.
fn sealed_hollow() -> Brep {
    let cyl = turned(&[(0.0, 0.0), (20.0, 0.0), (20.0, 30.0), (0.0, 30.0)], |p| p);
    // The hollow's faces look into the hollow: the outline is run the other way round.
    let hollow = turned(&[(0.0, 20.0), (8.0, 20.0), (8.0, 10.0), (0.0, 10.0)], |p| p);
    let mut b = cyl;
    let first = b.faces.len();
    b.faces.extend(hollow.faces.into_iter().map(|mut f| {
        f.id += first;
        f
    }));
    b
}

/// A turned disc of 120 mm radius and 10 mm thick on a foot of 97.6 mm radius and 1 mm thick,
/// with a groove 0.5 mm high to 67.1 mm radius between them: (120 - 67.1) / 67.1 = 78.8 %.
fn grooved_disc() -> Brep {
    turned(
        &[
            (0.0, 0.0),
            (97.6, 0.0),
            (97.6, 1.0),
            (67.1, 1.0),
            (67.1, 1.5),
            (120.0, 1.5),
            (120.0, 11.5),
            (0.0, 11.5),
        ],
        |p| p,
    )
}

/// A bar of 10 mm radius and 60 mm long that lies on its side: no face stands square at the
/// opening, so no number for the stretch is to be used.
fn round_bar() -> Brep {
    turned(&[(0.0, 0.0), (10.0, 0.0), (10.0, 60.0), (0.0, 60.0)], |p| {
        [p[2], p[1], -p[0]]
    })
}

#[test]
fn a_lean_within_half_a_degree_is_taken_as_square_on_a_wall() {
    // CamCraftLabs#1219 item 1: a lean of 0.002 used to add a false "not measured" on F2. The
    // lean is within the half degree the docs take as square, so the answer is the straight one.
    let b = wall_uniform();
    for out in [UP, [0.002, 0.0, 1.0], [0.005, 0.0, 1.0]] {
        let s = check(&b, out);
        let label = format!("{out:?}");
        assert_one(&s, 66.7, 0.1, &label);
        assert_eq!(s.necks[0].faces, [2, 3], "{label}: {:?}", s.necks);
        assert_eq!(s.report.findings.len(), 1, "{label}: {:?}", s.report);
        assert_eq!(s.report.findings[0].severity, Severity::Note, "{label}");
    }
}

#[test]
fn a_stepped_block_with_a_leaning_way_out_has_no_false_finding() {
    // CamCraftLabs#1219 item 1: the wall above the ledge used to read "not measured" at a lean of
    // 0.005, because the leaning cut still clipped the ledge as a thin wedge before the first cut
    // that counts as a neck. Taken as square, the answer is the straight one.
    let b = l_block();
    for out in [UP, [0.002, 0.0, 1.0], [0.005, 0.0, 1.0], [0.0087, 0.0, 1.0]] {
        let s = check(&b, out);
        assert_one(&s, 66.7, 0.1, &format!("{out:?}"));
    }
}

#[test]
fn a_recess_the_board_closes_gets_no_silicone() {
    // CamCraftLabs#1219 item 2: the part stands on the board, so the board closes the recess of
    // the base and no silicone lies in it: no costly finding, at the default direction.
    assert_free(&check(&mug(), DOWN), "mug");
    // The same for the pocket of the blind-pocket example, which opens at the board too.
    assert_free(
        &check(&stored("examples/blind-pocket.brep.json"), DOWN),
        "blind-pocket",
    );
}

#[test]
fn a_sealed_hollow_holds_no_silicone() {
    // CamCraftLabs#1219 item 3: no silicone can get into a closed hollow, so its faces are not a
    // costly finding.
    assert_free(&check(&sealed_hollow(), DOWN), "sealed hollow");
}

#[test]
fn a_narrow_groove_under_a_wide_disc_keeps_its_stretch_when_the_way_out_leans() {
    // CamCraftLabs#1219 item 4: the lean of 0.005 is taken as square, so the groove reads the
    // same 78.8 % as along -Z, and its faces are not "not measured".
    let b = grooved_disc();
    for out in [DOWN, [0.005, 0.0, -1.0]] {
        let s = check(&b, out);
        let label = format!("{out:?}");
        assert_one(&s, 78.8, 0.2, &label);
        assert_eq!(s.necks[0].faces, [1, 2, 3, 4], "{label}: {:?}", s.necks);
    }
}

#[test]
fn a_round_end_gets_no_number() {
    // CamCraftLabs#1219 item 5: a bar that lies on its side has no flat face at the opening, so
    // the tool says the stretch is not measured instead of giving a number (33.3 % straight and
    // 15,300 % with a lean before).
    let b = round_bar();
    for out in [DOWN, [0.002, 0.0, -1.0]] {
        let s = check(&b, out);
        let label = format!("{out:?}");
        assert!(!s.square, "{label}");
        assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
        assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
        assert_eq!(s.report.findings.len(), 1, "{label}: {:?}", s.report);
        let f = &s.report.findings[0];
        assert_eq!(f.severity, Severity::Costly, "{label}");
        assert!(f.what.contains("is not measured"), "{label}: {f:?}");
        assert!(f.why.text.contains("is not to be used"), "{label}: {f:?}");
    }
}

#[test]
fn a_lean_beyond_half_a_degree_gets_no_number() {
    // The docs take a lean of up to about half a degree as square; beyond that the way out is not
    // square to any flat face at the opening, and no number is to be used (CamCraftLabs#1219).
    let s = check(&l_block(), [0.05, 0.0, 1.0]);
    assert!(!s.square);
    assert!(s.necks.is_empty(), "{:?}", s.necks);
    assert_eq!(s.report.findings.len(), 1, "{:?}", s.report);
    assert_eq!(s.report.findings[0].severity, Severity::Costly);
    assert!(s.report.findings[0].what.contains("is not measured"));
}
