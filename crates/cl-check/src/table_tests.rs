use super::*;
use crate::index::tool_axis;

fn table_a() -> Vec<Rotary> {
    vec![Rotary {
        letter: 'A',
        axis: [1.0, 0.0, 0.0],
        turns_part: true,
        pivot: [0.0; 3],
    }]
}

/// A posted move at the machine point `xyz` and angle `a` (degrees).
fn posted(line: usize, kind: MoveKind, xyz: [f64; 3], a: f64) -> Move {
    let r = table_a();
    Move {
        line,
        kind,
        from: [f64::NAN; 3],
        to: part_point(&r, &[a], xyz),
        arc: None,
        op: 0,
        axis: tool_axis(&r, &[a]),
    }
}

/// The CL form of the same pose (CamCraft writes the part-frame tip).
fn cl(line: usize, xyz: [f64; 3], a: f64) -> Move {
    Move {
        line,
        ..posted(line, MoveKind::Feed, xyz, a)
    }
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

#[test]
fn the_machine_point_comes_back_from_the_part_tip_and_axis() {
    let r = table_a();
    for a in [-77.344, 0.0, 90.0, 179.5, 540.0, 1620.0] {
        let p = [-6.69, 0.25, 10.3];
        let m = posted(1, MoveKind::Feed, p, a);
        assert!(close(machine_point(&r, m.to, m.axis), p), "A{a}");
    }
}

#[test]
fn a_clean_table_program_has_no_mismatch() {
    let r = table_a();
    // The post adds a block (A-75) between two CL moves; a full ring keeps
    // the same pose one turn later.
    let nc = [
        posted(19, MoveKind::Rapid, [0.0; 3], -77.344),
        posted(23, MoveKind::Feed, [-6.24, 0.0, 10.3], -77.344),
        posted(24, MoveKind::Simultaneous, [-6.69, 0.0, 10.3], -75.0),
        posted(25, MoveKind::Simultaneous, [-6.69, 0.0, 10.3], -70.0),
        posted(26, MoveKind::Simultaneous, [-6.69, 0.0, 10.3], 290.0),
    ];
    let c = [
        cl(0, [-6.24, 0.0, 10.3], -77.344),
        cl(1, [-6.69, 0.0, 10.3], -70.0),
        cl(2, [-6.69, 0.0, 10.3], 290.0),
    ];
    let (m, error) = axis_mismatches(&r, &nc, &c, 0.01);
    assert!(m.is_empty(), "{m:?}");
    assert_eq!(error, None);
}

#[test]
fn a_wrong_index_word_is_found_at_its_line_with_its_angle() {
    let r = table_a();
    // The index rapid (line 19) posted 10 degrees off: the plunge that
    // follows holds the wrong angle; the next block turns back on the path.
    let nc = [
        posted(19, MoveKind::Rapid, [f64::NAN; 3], -67.344),
        posted(20, MoveKind::Rapid, [-6.24, 0.0, 20.0], -67.344),
        posted(23, MoveKind::Feed, [-6.24, 0.0, 10.3], -67.344),
        posted(24, MoveKind::Simultaneous, [-6.69, 0.0, 10.3], -79.948),
    ];
    let c = [
        cl(0, [-6.24, 0.0, 10.3], -77.344),
        cl(1, [-6.69, 0.0, 10.3], -79.948),
    ];
    let (m, error) = axis_mismatches(&r, &nc, &c, 0.01);
    assert_eq!(error, None);
    assert_eq!(m.len(), 1, "{m:?}");
    assert_eq!((m[0].line, m[0].op, m[0].count), (19, 0, 1));
    assert!((m[0].degrees - 10.0).abs() < 1e-6, "{}", m[0].degrees);
    // The point is the first finite end of the run: line 20's.
    assert!(close(m[0].at, nc[1].to));
    assert!(close(m[0].cl_axis, tool_axis(&r, &[-77.344])));
}

#[test]
fn an_added_block_off_the_turn_is_a_mismatch() {
    let r = table_a();
    let nc = [
        posted(10, MoveKind::Simultaneous, [0.0, 0.0, 10.0], 0.0),
        posted(11, MoveKind::Simultaneous, [0.0, 0.0, 10.0], 25.0),
        posted(12, MoveKind::Simultaneous, [0.0, 0.0, 10.0], 20.0),
    ];
    let c = [cl(0, [0.0, 0.0, 10.0], 0.0), cl(1, [0.0, 0.0, 10.0], 20.0)];
    let (m, error) = axis_mismatches(&r, &nc, &c, 0.01);
    assert_eq!(error, None);
    assert_eq!(m.len(), 1, "{m:?}");
    assert_eq!(m[0].line, 11);
    assert!((m[0].degrees - 5.0).abs() < 1e-6, "{}", m[0].degrees);
    // Inside the turn it is fine.
    let mut ok = nc.clone();
    ok[1] = posted(11, MoveKind::Simultaneous, [0.0, 0.0, 10.0], 12.5);
    assert!(axis_mismatches(&r, &ok, &c, 0.01).0.is_empty());
}

#[test]
fn a_cl_move_without_a_posted_block_is_an_error() {
    let r = table_a();
    let nc = [posted(10, MoveKind::Feed, [0.0, 0.0, 10.0], 0.0)];
    let c = [cl(0, [0.0, 0.0, 10.0], 0.0), cl(7, [5.0, 0.0, 10.0], 0.0)];
    let (m, error) = axis_mismatches(&r, &nc, &c, 0.01);
    assert!(m.is_empty());
    let e = error.expect("missing block");
    assert!(
        e.contains("1 CL feed moves") && e.contains("CL move 7"),
        "{e}"
    );
}
