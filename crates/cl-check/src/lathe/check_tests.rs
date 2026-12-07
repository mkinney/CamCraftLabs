use super::*;
use crate::lathe::nc;

/// A bar wall r 5 from Z0 to Z10 (the part is the solid inside it).
fn wall() -> Profile {
    Profile::new(vec![[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]]).unwrap()
}

fn tools() -> Vec<ToolSpec> {
    vec![ToolSpec {
        name: "od".into(),
        tcode: Some(101),
        insert: Insert::Round {
            nose_radius: 0.4,
            centre: [1.0, 1.0],
        },
    }]
}

fn spec() -> OpSpec {
    OpSpec {
        name: "Turn".into(),
        tool: "od".into(),
        skip: None,
        tolerance: 0.05,
        leave: 0.0,
        z: Some([1.0, 9.0]),
        r: Some([4.0, 6.0]),
    }
}

/// An operation that turns the wall with the posted point `x` (diameter):
/// line 5 feeds in at Z0.5, line 6 is the cutting move to Z9.5.
fn prog(x: f64) -> String {
    format!(
        "(OPERATION: Turn - TURNING - G54)\nT0101\nG00 X14. Z0.5\nG00 X{} Z0.5\nG01 X{x} Z0.5 F0.05\nG01 X{x} Z9.5 F0.1\nG00 X14. Z9.5\n",
        x + 1.0
    )
}

fn run(text: &str, s: OpSpec) -> Result<Output, String> {
    let ops = nc::read(text, true)?;
    super::run(&ops, &[s], &tools(), &wall(), &Tolerances::default())
}

fn kinds(o: &Output) -> Vec<(Kind, usize)> {
    o.findings.iter().map(|f| (f.kind, f.line)).collect()
}

#[test]
fn a_pass_on_the_surface_is_clean() {
    // Posted point at r 5 (X10): the nose circle just touches the wall.
    let o = run(&prog(10.0), spec()).unwrap();
    assert_eq!(kinds(&o), vec![]);
    assert!(o.stats.min_margin > -0.01, "{:?}", o.stats);
    assert!(o.stats.samples > 100 && o.stats.profile_points > 100);
}

#[test]
fn a_cut_into_the_profile_is_a_gouge_at_its_line() {
    let o = run(&prog(9.4), spec()).unwrap();
    // The feed-in (line 5) ends 0.3 mm in, and the cut (line 6) stays there;
    // the rapid before them ends at r 5.2 and is clear.
    // The retract rapid (line 7) starts 0.3 mm inside the part as well.
    assert_eq!(
        kinds(&o),
        vec![(Kind::Gouge, 5), (Kind::Gouge, 6), (Kind::RapidGouge, 7)]
    );
    let f = &o.findings[1];
    assert!((f.depth - 0.3).abs() < 0.01, "{}", f.depth);
    assert!(f.count > 10);
}

#[test]
fn a_dip_within_the_operation_tolerance_is_not_a_finding() {
    // 0.03 mm in: above the gouge limit (0.01) but inside the 0.05 path tolerance.
    assert_eq!(kinds(&run(&prog(9.94), spec()).unwrap()), vec![]);
    let mut s = spec();
    s.tolerance = 0.0;
    let o = run(&prog(9.94), s).unwrap();
    assert_eq!(kinds(&o), vec![(Kind::Gouge, 5), (Kind::Gouge, 6)]);
}

#[test]
fn material_left_beyond_the_stock_to_leave_is_a_leftover() {
    let o = run(&prog(10.4), spec()).unwrap();
    assert_eq!(kinds(&o), vec![(Kind::Leftover, 6)]);
    assert!((o.findings[0].depth - 0.2).abs() < 0.01);
    let mut s = spec();
    s.leave = 0.2;
    assert_eq!(kinds(&run(&prog(10.4), s).unwrap()), vec![]);
}

#[test]
fn a_pass_that_stops_short_leaves_the_end_of_the_wall() {
    let t = "(OPERATION: Turn - TURNING - G54)\nT0101\nG00 X12. Z0.5\nG01 X10. Z0.5 F0.1\nG01 X10. Z5. F0.1\nG00 X12. Z5.\n";
    let o = run(t, spec()).unwrap();
    assert_eq!(kinds(&o), vec![(Kind::Leftover, 5)]);
    assert!(o.findings[0].at[1] > 5.0, "the leftover is beyond Z5");
}

#[test]
fn a_rapid_into_the_part_is_a_rapid_gouge() {
    let t = "(OPERATION: Turn - TURNING - G54)\nT0101\nG00 X14. Z0.5\nG00 X8. Z0.5\nG01 X10. Z0.5 F0.1\nG01 X10. Z9.5 F0.1\n";
    let o = run(t, spec()).unwrap();
    assert!(
        kinds(&o).contains(&(Kind::RapidGouge, 4)),
        "{:?}",
        kinds(&o)
    );
}

#[test]
fn an_inside_corner_smaller_than_the_nose_is_not_a_leftover() {
    // A shoulder: r 10 up to Z5, a face to r 8, then r 8 up. The corner
    // (8, 5) is concave and the 0.4 mm nose cannot reach into it.
    let p = Profile::new(vec![
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 5.0],
        [8.0, 5.0],
        [8.0, 10.0],
        [0.0, 10.0],
    ])
    .unwrap();
    let window = || OpSpec {
        z: Some([5.0, 9.0]),
        r: Some([8.0, 9.5]),
        ..spec()
    };
    let t = "(OPERATION: Turn - TURNING - G54)\nT0101\nG00 X20. Z5.\nG01 X16. Z5. F0.1\nG01 X16. Z9. F0.1\n";
    let ops = nc::read(t, true).unwrap();
    let o = super::run(&ops, &[window()], &tools(), &p, &Tolerances::default()).unwrap();
    assert_eq!(kinds(&o), vec![], "{:?}", o.findings);
    assert!(o.stats.unreachable > 0, "the corner points are counted");
    assert!(o.notes.iter().any(|n| n.contains("cannot reach")));
    // The same pass cut short leaves reachable wall: a finding.
    let short = nc::read(&t.replace("Z9.", "Z7."), true).unwrap();
    let o = super::run(&short, &[window()], &tools(), &p, &Tolerances::default()).unwrap();
    assert_eq!(kinds(&o), vec![(Kind::Leftover, 5)]);
}

#[test]
fn an_operation_with_no_feed_move_says_so() {
    let t = "(OPERATION: Turn - TURNING - G54)\nT0101\nG00 X14. Z0.5\n";
    let o = run(t, spec()).unwrap();
    assert!(o.notes.iter().any(|n| n.contains("no feed move")));
    assert_eq!(kinds(&o), vec![]);
}

#[test]
fn a_skipped_operation_is_noted_and_needs_no_tool() {
    let s = OpSpec {
        tool: String::new(),
        skip: Some("thread insert has no shape".into()),
        ..spec()
    };
    // Even a path through the part is not judged; the note says why.
    let o = run(&prog(8.0), s).unwrap();
    assert_eq!(kinds(&o), vec![]);
    assert!(
        o.notes
            .iter()
            .any(|n| n.contains("thread insert has no shape"))
    );
    assert_eq!(o.stats.ops, 0);
}

#[test]
fn threading_is_noted_not_checked() {
    let t = "(OPERATION: Turn - TURNING - G54)\nT0101\nG00 X14. Z0.5\nG32 Z5. F1.5\n";
    let o = run(t, spec()).unwrap();
    assert!(o.notes.iter().any(|n| n.contains("threading")));
}

#[test]
fn mismatched_data_is_refused() {
    let ok = prog(10.0);
    let e = run(&ok.replace("T0101", "T0202"), spec()).unwrap_err();
    assert!(e.contains("T0202") && e.contains("T0101"), "{e}");
    let mut s = spec();
    s.name = "Other".into();
    let e = run(&ok, s).unwrap_err();
    assert!(e.contains("not in the program"), "{e}");
    let mut s = spec();
    s.tool = "none".into();
    assert!(run(&ok, s).unwrap_err().contains("no tool"));
    let mut s = spec();
    s.tolerance = f64::NAN;
    assert!(run(&ok, s).is_err());
}

#[test]
fn an_unknown_operation_in_the_program_has_no_case_data() {
    let t = format!(
        "{}(OPERATION: Extra - TURNING - G54)\nG00 X12. Z1.\n",
        prog(10.0)
    );
    let e = run(&t, spec()).unwrap_err();
    assert!(e.contains("\"Extra\" has no case data"), "{e}");
}

#[test]
fn bad_tolerances_and_huge_runs_are_refused() {
    let ops = nc::read(&prog(10.0), true).unwrap();
    for t in [
        Tolerances {
            gouge: 0.0,
            ..Tolerances::default()
        },
        Tolerances {
            step: f64::NAN,
            ..Tolerances::default()
        },
        Tolerances {
            pitch: -1.0,
            ..Tolerances::default()
        },
    ] {
        assert!(super::run(&ops, &[spec()], &tools(), &wall(), &t).is_err());
    }
    // A tiny step is refused before any sample is made, not run for hours.
    let t = Tolerances {
        step: 1e-9,
        pitch: 1e-9,
        ..Tolerances::default()
    };
    let e = super::run(&ops, &[spec()], &tools(), &wall(), &t).unwrap_err();
    assert!(e.contains("too many"), "{e}");
}
