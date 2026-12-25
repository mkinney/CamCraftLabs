//! A hollow that a touching body closes is no finding, and the text on a round end says that the
//! list of faces is not complete (CamCraftLabs#1275), each answer worked by hand.
//! Provenance: our own parts and sums.

mod block_parts;
mod common;

use block_parts::blocks;
use common::data;
use findings::Severity;
use machinability::brep::Brep;
use mold::stretch::{Stretch, StretchSettings, stretch};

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

fn assert_free(s: &Stretch, label: &str) {
    assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
    assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
    assert!(s.report.findings.is_empty(), "{label}: {:?}", s.report);
}

/// One costly finding on `faces` faces that hold the silicone inside, and no neck outside.
fn assert_held(s: &Stretch, faces: &[usize], label: &str) {
    assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
    assert_eq!(&s.not_measured, faces, "{label}: {:?}", s.not_measured);
    assert_eq!(s.report.findings.len(), 1, "{label}: {:?}", s.report);
    assert_eq!(s.report.findings[0].severity, Severity::Costly, "{label}");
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

/// A block of 80 x 80 x 20 mm with a 20 x 20 x 10 mm recess in its top face, opening up at
/// z = 20: the lower half of a hollow between the two bodies of the tests below.
fn base() -> Brep {
    blocks(&[
        (true, [0.0, 0.0, 0.0], [80.0, 80.0, 20.0]),
        (false, [30.0, 30.0, 10.0], [50.0, 50.0, 20.0]),
    ])
}

#[test]
fn a_recess_that_a_touching_body_closes_is_no_finding() {
    // A plain block on the base, touching its top face: the empty space of the recess does not
    // run through the joint of the two bodies, so no silicone gets in.
    let touching = blocks(&[(true, [0.0, 0.0, 20.0], [80.0, 80.0, 40.0])]);
    for out in [DOWN, UP] {
        assert_free(
            &check(&both(base(), touching.clone()), out),
            &format!("touching {out:?}"),
        );
    }
    // The same with a 1 mm gap: the empty space runs out through the gap, and the recess holds
    // the silicone again: its four walls and floor (F1, F2, F5, F6, F9), the top of the base
    // (F10) and the bottom of the block (F15), the faces the silicone reaches through the gap.
    let gapped = blocks(&[(true, [0.0, 0.0, 21.0], [80.0, 80.0, 41.0])]);
    for out in [DOWN, UP] {
        assert_held(
            &check(&both(base(), gapped.clone()), out),
            &[1, 2, 5, 6, 9, 10, 15],
            &format!("gap {out:?}"),
        );
    }
}

#[test]
fn a_hollow_between_two_touching_bodies_is_no_finding() {
    // Each body carries half of the hollow: the base the floor and the lower half of the walls,
    // the block on it the upper half. Together the two bodies close the hollow of
    // 20 x 20 x 20 mm at z = 10 to 30.
    let upper = blocks(&[
        (true, [0.0, 0.0, 20.0], [80.0, 80.0, 40.0]),
        (false, [30.0, 30.0, 20.0], [50.0, 50.0, 30.0]),
    ]);
    for out in [DOWN, UP] {
        assert_free(
            &check(&both(base(), upper.clone()), out),
            &format!("touching {out:?}"),
        );
    }
    // With a 1 mm gap the two halves join into one hollow that runs out through the gap: every
    // face of it holds silicone, the walls and floor of the base (F1, F2, F5, F6, F9), its top
    // (F10), and the walls, bottom and ceiling of the block (F12, F13, F16, F17, F19, F20).
    let gapped = blocks(&[
        (true, [0.0, 0.0, 21.0], [80.0, 80.0, 41.0]),
        (false, [30.0, 30.0, 21.0], [50.0, 50.0, 31.0]),
    ]);
    for out in [DOWN, UP] {
        assert_held(
            &check(&both(base(), gapped.clone()), out),
            &[1, 2, 5, 6, 9, 10, 12, 13, 16, 17, 19, 20],
            &format!("gap {out:?}"),
        );
    }
}

#[test]
fn the_stored_mold_halves_along_plus_z_hold_no_silicone() {
    // The two halves of a resin mold, as stored: each half carries its own recess, and where the
    // halves touch the hollow between them is closed. Along +Z the tool named 27 faces before
    // CamCraftLabs#1275; none is a finding now.
    let halves = stored("make/resin-boss.halves.brep.json");
    assert_free(&check(&halves, UP), "resin-boss +Z");
}

#[test]
fn the_text_says_on_a_round_end_that_the_list_of_faces_is_not_complete() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::stretch_cli::run(&args).expect("output")
    };
    // The flanged pipe on its round side: the stretch is not measured, its bore (F3) is named,
    // and the text says that the list of faces is not complete (CamCraftLabs#1275).
    let pipe = data("examples/flanged-pipe.brep.json");
    let text = run(&[pipe.as_str(), "--out", "1,0,0"]);
    assert!(text.contains("the stretch is not measured"), "{text}");
    assert!(text.contains("F3"), "{text}");
    assert!(text.contains("the list of faces is not complete"), "{text}");
    assert!(
        text.contains("only the faces where the silicone stands between two walls"),
        "{text}"
    );
}

#[test]
fn a_measured_part_keeps_the_short_text() {
    // A box with a hollow and a mouth in its top: the way out is square and a number stands, so
    // the six faces of the hollow are named with the short text, without the note of the round
    // end.
    let b = blocks(&[
        (true, [0.0, 0.0, 0.0], [80.0, 80.0, 60.0]),
        (false, [10.0, 10.0, 10.0], [70.0, 70.0, 50.0]),
        (false, [37.0, 37.0, 50.0], [43.0, 43.0, 60.0]),
    ]);
    let s = check(&b, DOWN);
    assert!(s.measured, "{:?}", s.report);
    assert_eq!(s.not_measured.len(), 6, "{:?}", s.not_measured);
    let why = &s.report.findings[0].why.text;
    assert!(
        why.contains("How far the silicone must give way there is not measured."),
        "{why}"
    );
    assert!(!why.contains("not complete"), "{why}");
}
