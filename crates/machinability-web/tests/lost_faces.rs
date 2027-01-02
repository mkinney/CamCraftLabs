//! A face that the STEP library leaves out of the part is named, not passed over (CamCraftLabs#1656):
//! a round whose torus cuts through itself loses its whole face, and the file is refused with the
//! number of each face and the reason, so no part with a hole in its skin is rated "easy". The
//! parts of the issue are made here. Provenance: our own test geometry; the right answers are
//! worked out in the comments.

#[allow(dead_code)] // each test file compiles this module for itself
mod stepgen;

use machinability::brep::UNREAD;
use machinability::{Settings, analyze};
use machinability_web::step;
use stepgen::{box_round::box_round, post::post};

/// The posts of the issue: D12 with its top edge rounded R3.175 (1/8 in), and D25 with R6.35
/// (1/4 in). Each round runs about (d/2 - r) with a tube of r, so its torus cuts through itself
/// and the STEP library refuses it: the file is refused, naming the face.
#[test]
fn the_posts_of_the_issue_are_refused_by_name() {
    for (d, r) in [(12.0, 3.175), (25.0, 6.35)] {
        let e = step::read(&post(d, 20.0, r)).expect_err("the spindle torus is refused");
        assert!(e.contains("face 1"), "{e}");
        assert!(e.contains("torus"), "{e}");
        assert!(e.contains("cuts through itself"), "{e}");
    }
}

/// The box of the issue: upright corners R6, top edge R3.175 and R4. Each corner blend is a torus
/// of major 6 - r and tube r, a spindle when the top round is more than a quarter of the corner
/// round, so the four corner faces (13 to 16 in the file) are refused together.
#[test]
fn the_boxes_of_the_issue_are_refused_by_name() {
    for top in [3.175, 4.0] {
        let e = step::read(&box_round([40.0, 30.0, 20.0], 6.0, top))
            .expect_err("the spindle tori are refused");
        for n in 13..=16 {
            assert!(e.contains(&format!("face {n}")), "{e}");
        }
        assert!(e.contains("4 faces of the file cannot be read"), "{e}");
    }
}

/// A good part gets no such line. The issue also lists a top edge of R2.54: on R6 corners that
/// round is no spindle torus (its tube, 2.54, is less than the radius it runs about, 3.46), so
/// the file reads whole -- it is one of the good parts.
#[test]
fn a_good_part_gets_no_such_line() {
    let b = step::read(&post(12.0, 20.0, 3.0)).expect("the post");
    assert_eq!(b.faces.len(), 4);
    let b = step::read(&post(25.0, 20.0, 6.0)).expect("the post");
    assert_eq!(b.faces.len(), 4);
    let b = step::read(&box_round([40.0, 30.0, 20.0], 6.0, 2.54)).expect("the box");
    assert_eq!(b.faces.len(), 18);
    assert!(b.volume > 23_000.0 && b.volume < 24_000.0, "{}", b.volume);
}

/// The rating names the face it could not read and gives no score: a part with a face missing is
/// no "easy" part (MACH-FACE-UNREAD, CamCraftLabs#1630).
#[test]
fn the_rating_names_the_face_and_gives_no_easy() {
    let b = step::read_to_rate(&post(12.0, 20.0, 3.175)).expect("the part with a stand-in");
    assert_eq!(b.faces.len(), 4);
    let unread: Vec<usize> = b
        .faces
        .iter()
        .filter(|f| f.kind == UNREAD)
        .map(|f| f.id)
        .collect();
    assert_eq!(unread, [1]);
    let a = analyze("part", &b, &Settings::default()).expect("an analysis");
    let said: Vec<_> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-FACE-UNREAD")
        .collect();
    assert_eq!(said.len(), 1, "{:?}", a.report.findings);
    assert!(said[0].what.contains("face 1"), "{}", said[0].what);
    said[0].validate().expect("complete finding");
    // No score at all: nobody knows the whole part.
    assert!(a.score.is_nan(), "{}", a.score);
    assert_eq!(a.unread, [1]);
}

/// The backstop of the count: a shell that names a face that is not in the file. The library
/// leaves it out, and the reader says how many faces and where, though no surface check named it.
#[test]
fn a_face_that_is_not_in_the_file_is_named_by_the_count() {
    let text = post(12.0, 20.0, 3.0);
    let line = text
        .lines()
        .find(|l| l.contains("CLOSED_SHELL"))
        .expect("the shell");
    let dangling = text.replace(line, &line.replace("));", ",#9999));"));
    let e = step::read(&dangling).expect_err("the dangling face is named");
    assert!(e.contains("1 of the 5 faces"), "{e}");
    assert!(e.contains("face 4"), "{e}");
}
