//! Where silicone runs to with the board closed, a foot with a little draft, and what the command
//! prints when nothing is measured (CamCraftLabs#1219, RESIN-STRETCH), each answer worked by hand.
//! Provenance: our own parts and sums.

mod block_parts;
mod common;
mod turned;

use block_parts::{Block, blocks};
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

fn assert_free(s: &Stretch, label: &str) {
    assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
    assert!(s.not_measured.is_empty(), "{label}: {:?}", s.not_measured);
    assert!(s.report.findings.is_empty(), "{label}: {:?}", s.report);
}

/// One costly finding on `faces` faces that hold the silicone inside, and no neck outside.
fn assert_held(s: &Stretch, faces: usize, label: &str) {
    assert!(s.necks.is_empty(), "{label}: {:?}", s.necks);
    assert_eq!(s.not_measured.len(), faces, "{label}: {:?}", s.not_measured);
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

/// A box of 80 x 80 x 60 mm with a hollow of 60 x 60 x 40 mm in its middle, and what `more` cuts.
fn hollow_box(more: &[Block]) -> Brep {
    let mut all = vec![
        (true, [0.0, 0.0, 0.0], [80.0, 80.0, 60.0]),
        (false, [10.0, 10.0, 10.0], [70.0, 70.0, 50.0]),
    ];
    all.extend_from_slice(more);
    blocks(&all)
}

#[test]
fn a_hollow_with_a_mouth_in_the_far_side_holds_the_silicone_wherever_the_mouth_is() {
    // The silicone runs in through the top, and the six sides of the hollow hold it.
    for wide in [1.0, 10.0, 20.0, 30.0] {
        for x in [10.0, 40.0 - wide / 2.0, 70.0 - wide] {
            for y in [10.0, 40.0 - wide / 2.0, 70.0 - wide] {
                let b = hollow_box(&[(false, [x, y, 50.0], [x + wide, y + wide, 60.0])]);
                assert_held(&check(&b, DOWN), 6, &format!("{wide} at {x}, {y}"));
            }
        }
    }
}

#[test]
fn a_hollow_that_opens_only_at_the_board_or_not_at_all_gets_no_silicone() {
    assert_free(&check(&hollow_box(&[]), DOWN), "sealed");
    // The mouth stands on the board, which closes it.
    let b = hollow_box(&[(false, [30.0, 30.0, 0.0], [50.0, 50.0, 10.0])]);
    assert_free(&check(&b, DOWN), "closed by the board");
    // The other way out, that mouth is open and the hollow is full.
    assert_held(&check(&b, UP), 6, "the mouth away from the board");
}

#[test]
fn a_winding_duct_of_one_millimeter_fills_the_hollow() {
    // Up from the roof of the hollow, along inside the top wall, and up again.
    let b = hollow_box(&[
        (false, [40.0, 40.0, 50.0], [41.0, 41.0, 54.0]),
        (false, [40.0, 40.0, 53.0], [75.0, 41.0, 54.0]),
        (false, [74.0, 40.0, 53.0], [75.0, 41.0, 60.0]),
    ]);
    let s = check(&b, DOWN);
    let first = b.faces.iter().filter(|f| {
        let inside = |p: &P| (0..3).all(|k| p[k] >= 10.0 && p[k] <= [70.0, 70.0, 50.0][k]);
        f.vertices.iter().all(inside)
    });
    let hollow: Vec<usize> = first.map(|f| f.id).collect();
    assert_eq!(hollow.len(), 6);
    assert!(
        hollow.iter().all(|f| s.not_measured.contains(f)),
        "{hollow:?}: {:?}",
        s.not_measured
    );
}

#[test]
fn a_recess_in_the_base_with_a_hole_in_its_side_holds_the_silicone() {
    let base = (true, [0.0, 0.0, 0.0], [80.0, 80.0, 60.0]);
    let recess = (false, [10.0, 10.0, 0.0], [70.0, 70.0, 20.0]);
    assert_free(&check(&blocks(&[base, recess]), DOWN), "no hole");
    // The hole is 4 x 4 mm, 5 mm over the board: silicone runs through it into the recess.
    let hole = (false, [70.0, 38.0, 5.0], [80.0, 42.0, 9.0]);
    let s = check(&blocks(&[base, recess, hole]), DOWN);
    assert!(s.necks.is_empty(), "{:?}", s.necks);
    assert!(!s.not_measured.is_empty(), "{:?}", s.report);
}

#[test]
fn a_loose_body_in_a_hollow_changes_nothing() {
    // Its surface touches no other one: what lies round it is told by what it faces.
    let loose = || blocks(&[(true, [30.0, 30.0, 20.0], [50.0, 50.0, 40.0])]);
    assert_free(&check(&both(hollow_box(&[]), loose()), DOWN), "sealed");
    let mouth = (false, [30.0, 30.0, 50.0], [50.0, 50.0, 60.0]);
    let s = check(&both(hollow_box(&[mouth]), loose()), DOWN);
    // The six sides of the hollow, whatever the loose body adds to them.
    assert!(s.not_measured.len() >= 6, "{:?}", s.not_measured);
}

#[test]
fn a_groove_in_a_bore_lists_all_its_faces_at_any_depth() {
    // A tube of 40 mm outside and 10 mm bore radius with a groove between 11 and 19 mm.
    for deep in [1.0, 3.0, 4.0, 8.0, 20.0] {
        let o = [
            (10.0, 0.0),
            (40.0, 0.0),
            (40.0, 30.0),
            (10.0, 30.0),
            (10.0, 19.0),
            (10.0 + deep, 19.0),
            (10.0 + deep, 11.0),
            (10.0, 11.0),
        ];
        for out in [DOWN, UP] {
            let s = check(&turned(&o, |p| p), out);
            assert_eq!(s.not_measured, [4, 5, 6], "{deep}, {out:?}");
        }
    }
}

#[test]
fn a_vase_lists_every_face_of_its_hollow_at_any_mouth() {
    // 30 mm radius inside and 60 mm deep: its floor, its wall and the underside of its lip.
    for mouth in [5.0, 15.0, 26.0] {
        let o = [
            (0.0, 0.0),
            (35.0, 0.0),
            (35.0, 70.0),
            (mouth, 70.0),
            (mouth, 65.0),
            (30.0, 65.0),
            (30.0, 5.0),
            (0.0, 5.0),
        ];
        let s = check(&turned(&o, |p| p), DOWN);
        assert_eq!(s.not_measured, [4, 5, 6], "{mouth}");
    }
}

/// A plate of 12 x 40 mm on a foot of 2 x 40 mm whose underside leans by `degrees`.
fn drafted_foot(degrees: f64) -> Brep {
    let mut b = blocks(&[
        (true, [5.0, 0.0, 0.0], [7.0, 40.0, 10.0]),
        (true, [0.0, 0.0, 10.0], [12.0, 40.0, 15.0]),
    ]);
    let slope = degrees.to_radians().tan();
    for p in b.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        if p[2] == 0.0 {
            p[2] = (p[0] - 5.0) * slope;
        }
    }
    b
}

#[test]
fn a_foot_with_a_little_draft_keeps_its_number() {
    // 2 x (12 + 40) over 2 x (2 + 40) mm: 23.8 %, the same as on a level foot.
    for degrees in [0.0, 1.0, 3.0] {
        let s = check(&drafted_foot(degrees), DOWN);
        assert_eq!(s.necks.len(), 1, "{degrees}: {:?}", s.report);
        let got = s.necks[0].stretch_pct;
        assert!((got - 23.8).abs() < 0.1, "{degrees}: {got}");
    }
    // A disc of 20 mm radius on a turned foot of 10 mm radius, coned: 20 / 10 - 1 = 100 %.
    for cone in [0.05, 0.1] {
        let o = [
            (0.0, 0.0),
            (10.0, cone),
            (10.0, 10.0),
            (20.0, 10.0),
            (20.0, 15.0),
            (0.0, 15.0),
        ];
        let s = check(&turned(&o, |p| p), DOWN);
        assert_eq!(s.necks.len(), 1, "{cone}: {:?}", s.report);
        let got = s.necks[0].stretch_pct;
        assert!((got - 100.0).abs() < 0.1, "{cone}: {got}");
    }
}

#[test]
fn a_foot_that_falls_away_further_gets_no_number() {
    // Five degrees over 2 mm fall away by 0.17 mm, more than the docs allow: the true 23.8 % was
    // told as "at least 30.0 %" there.
    let s = check(&drafted_foot(5.0), DOWN);
    assert!(s.necks.is_empty(), "{:?}", s.necks);
    assert_eq!(s.report.findings.len(), 1, "{:?}", s.report);
    assert_eq!(s.report.findings[0].severity, Severity::Costly);
}

#[test]
fn the_command_prints_no_number_when_nothing_is_measured() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::stretch_cli::run(&args).expect("output")
    };
    let wall = data("parts/wall_uniform.brep.json");
    let lean = ["--out", "0.05,0,1"];
    let text = run(&[&[wall.as_str()], &lean[..]].concat());
    let first = text.lines().next().expect("a line");
    assert!(first.contains("the stretch is not measured"), "{first}");
    assert!(!text.contains("0.0 %"), "{text}");
    // The limits do not promise a number there.
    assert!(!text.contains("comes out much too large"), "{text}");
    assert!(text.contains("is not measured and no number"), "{text}");
    // In the JSON, empty necks stand for "not measured" on the wall and for "no undercut" on the
    // medallion.
    let clean = data("examples/medallion.brep.json");
    for (args, measured) in [
        ([&[wall.as_str()], &lean[..]].concat(), false),
        (vec![clean.as_str()], true),
    ] {
        let json = run(&[&args[..], &["--format", "json"]].concat());
        let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
        assert_eq!(v["necks"], serde_json::json!([]), "{args:?}");
        assert_eq!(v["measured"], measured, "{args:?}");
    }
}

#[test]
fn a_part_on_its_side_still_names_the_faces_that_hold_silicone_inside() {
    // The flanged pipe on its round side: no number, but its bore (F3) is full of silicone.
    let pipe = stored("examples/flanged-pipe.brep.json");
    // The grooved ring: silicone stands between the two sides of the groove (F0, F3).
    let ring = stored("examples/grooved-ring.brep.json");
    for out in [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0]] {
        for (b, held) in [(&pipe, &[3][..]), (&ring, &[0, 3])] {
            let s = check(b, out);
            assert!(!s.measured && s.necks.is_empty(), "{out:?}: {:?}", s.necks);
            assert_eq!(s.report.findings.len(), 2, "{out:?}: {:?}", s.report);
            for f in held {
                assert!(s.not_measured.contains(f), "{out:?}: {:?}", s.not_measured);
            }
        }
    }
    // A cup on its side: the wall of its hollow (F3) and its floor (F4), nothing on the outside.
    let o = [
        (0.0, 0.0),
        (30.0, 0.0),
        (30.0, 40.0),
        (25.0, 40.0),
        (25.0, 5.0),
        (0.0, 5.0),
    ];
    let s = check(&turned(&o, |p| p), [1.0, 0.0, 0.0]);
    assert!(!s.measured, "{:?}", s.report);
    assert_eq!(s.not_measured, [3, 4], "the wall and the floor of the cup");
}

#[test]
fn an_axis_is_not_turned_to_a_side_with_draft() {
    // The side of the plate has half a degree of draft. Along the axis the opposite side has the
    // same draft the other way and is free: no undercut of 0.0 % there.
    let b = stored("make/draft-tormach.part.brep.json");
    for out in [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ] {
        let s = check(&b, out);
        assert!(s.necks.is_empty(), "{out:?}: {:?}", s.necks);
    }
}
