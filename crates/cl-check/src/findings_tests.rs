use super::*;
use crate::case::{Op, Shape};
use crate::{Move, MoveKind};

fn tol() -> Tolerances {
    Tolerances {
        gouge: 0.01,
        stock_to_leave: 0.05,
        stock_to_leave_levels: 4,
        sample_step: 0.5,
        sim_gouge: 0.1,
        leftover: 0.2,
        sim_resolution: 0.1,
        envelope_grid: 0.2,
        envelope_dilate: 0.3,
        cluster: 1.0,
        axis_degrees: 0.01,
    }
}

fn case(stl: f64) -> Case {
    Case {
        name: "t".into(),
        nc: String::new(),
        mesh: String::new(),
        camproj: None,
        stock_min: [0.0; 3],
        stock_max: [1.0; 3],
        stock_to_leave: 0.0,
        indexed: false,
        rtcp: None,
        table_pivot: None,
        op: vec![Op {
            name: "R".into(),
            tool: "EM".into(),
            tool_number: 1,
            shape: Shape::Flat,
            diameter: 6.0,
            corner_r: 0.0,
            stock_to_leave: stl,
            tolerance: 0.0,
            floor_z: 0.0,
        }],
    }
}

fn feed(line: usize) -> Move {
    Move {
        line,
        kind: MoveKind::Feed,
        from: [0.0; 3],
        to: [1.0, 0.0, 0.0],
        arc: None,
        op: 0,
        axis: [0.0, 0.0, 1.0],
    }
}

#[test]
fn gouge_is_reported_once_per_line_at_its_deepest_sample() {
    let moves = vec![feed(10), feed(11)];
    let s = |mv, z| Sample {
        mv,
        p: [0.0, 0.0, z],
    };
    let samples = vec![s(0, 1.0), s(0, 0.95), s(0, 0.98), s(1, 1.0)];
    let drops = vec![vec![1.0]; 4];
    let (f, st) = path(&case(0.0), &moves, &samples, &drops, &tol()).expect("checks");
    assert_eq!(f.len(), 1);
    assert_eq!(
        (f[0].kind, f[0].line, f[0].count),
        (Kind::Gouge, Some(10), 2)
    );
    assert!((f[0].depth - 0.05).abs() < 1e-12);
    assert_eq!((st.below, st.below_tol), (2, 2));
    assert!((st.min_margin + 0.05).abs() < 1e-12);
}

#[test]
fn within_tolerance_is_not_a_finding() {
    let samples = vec![Sample {
        mv: 0,
        p: [0.0, 0.0, 0.995],
    }];
    let (f, st) = path(&case(0.0), &[feed(1)], &samples, &[vec![1.0]], &tol()).expect("checks");
    assert!(f.is_empty());
    assert_eq!((st.below, st.below_tol), (1, 0));
}

#[test]
fn stock_kept_is_the_largest_grow_level_the_tip_stays_on() {
    // 0.4 stock to leave in 4 levels (0.1 each). The tool grown by g drops to
    // 0.5 + g, so a tip at z keeps the levels with 0.5 + 2g <= z.
    let tip = |z| Sample {
        mv: 0,
        p: [0.0, 0.0, z],
    };
    let d: Vec<f64> = grow_levels(0.4, 4).iter().map(|g| 0.5 + g).collect();
    assert_eq!(d.len(), 5);
    // z = 1.0 keeps 0.25 -> level 0.2; 0.2 short of 0.4: a finding.
    let (f, _) = path(
        &case(0.4),
        &[feed(3)],
        &[tip(1.0)],
        std::slice::from_ref(&d),
        &tol(),
    )
    .expect("checks");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].kind, Kind::StockToLeave);
    assert!((f[0].depth - 0.2).abs() < 1e-9);
    // z = 1.3 keeps every level: no finding.
    let (f, _) = path(
        &case(0.4),
        &[feed(3)],
        &[tip(1.3)],
        std::slice::from_ref(&d),
        &tol(),
    )
    .expect("checks");
    assert!(f.is_empty());
    // The wrong number of levels is an error.
    assert!(path(&case(0.4), &[feed(3)], &[tip(1.3)], &[vec![0.5]], &tol()).is_err());
}

#[test]
fn a_dip_within_the_operation_tolerance_is_counted_not_reported() {
    let mut c = case(0.0);
    c.op[0].tolerance = 0.1;
    let tip = |z| Sample {
        mv: 0,
        p: [0.0, 0.0, z],
    };
    let (f, st) = path(
        &c,
        &[feed(1)],
        &[tip(0.95), tip(0.85)],
        &[vec![1.0], vec![1.0]],
        &tol(),
    )
    .expect("checks");
    assert_eq!(f.len(), 1);
    assert!((f[0].depth - 0.15).abs() < 1e-9);
    assert_eq!((st.below_tol, st.within_op_tolerance), (2, 1));
}

#[test]
fn a_dip_within_tolerance_still_reports_the_lost_stock_to_leave() {
    // 0.4 stock to leave and a 0.1 tolerance: a tip 0.05 below the surface
    // removed the whole allowance, so it is a StockToLeave finding.
    let mut c = case(0.4);
    c.op[0].tolerance = 0.1;
    let tip = Sample {
        mv: 0,
        p: [0.0, 0.0, 0.95],
    };
    let d: Vec<f64> = grow_levels(0.4, 4).iter().map(|g| 0.5 + g + 0.5).collect();
    let (f, st) = path(&c, &[feed(5)], &[tip], std::slice::from_ref(&d), &tol()).expect("checks");
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].kind, f[0].line), (Kind::StockToLeave, Some(5)));
    assert!((f[0].depth - 0.45).abs() < 1e-9);
    assert_eq!(st.within_op_tolerance, 1);
}

#[test]
fn oracle_count_mismatch_is_an_error() {
    let samples = vec![Sample { mv: 0, p: [0.0; 3] }];
    assert!(path(&case(0.0), &[feed(1)], &samples, &[], &tol()).is_err());
}

#[test]
fn stock_rows_are_classified_and_clustered() {
    let rows = parse_rows(
        "0 0 5 0.5 9\n0.5 0.5 5 0.3 9\n\
         20 20 9 -1.0 5\n20.6 20 9 -0.8 5\n\
         40 40 4 -1.0 9\n\
         60 60 4 0.05 9\n",
    )
    .expect("parses");
    let (f, st) = stock(&case(0.0), &rows, &tol());
    assert_eq!(st.vertices, 6);
    assert_eq!(
        (
            st.gouge_vertices,
            st.leftover_vertices,
            st.unreachable_vertices
        ),
        (2, 2, 1)
    );
    assert_eq!(f.len(), 2);
    assert_eq!((f[0].kind, f[0].count), (Kind::SimGouge, 2));
    assert!((f[0].depth - 0.5).abs() < 1e-12);
    assert_eq!((f[1].kind, f[1].count), (Kind::Leftover, 2));
    assert!((st.max_inside - 0.5).abs() < 1e-12 && (st.max_outside - 1.0).abs() < 1e-12);
}

#[test]
fn far_apart_hits_are_separate_regions() {
    let rows = parse_rows("0 0 5 0.5 9\n10 0 5 0.5 9\n").expect("parses");
    let (f, _) = stock(&case(0.0), &rows, &tol());
    assert_eq!(f.len(), 2);
}

#[test]
fn bad_rows_are_errors() {
    assert!(parse_rows("1 2 3\n").is_err());
    assert!(parse_rows("1 2 3 x 5\n").is_err());
}

#[test]
fn a_rapid_below_the_surface_is_a_rapid_gouge_with_no_tolerance() {
    let mut c = case(0.5);
    c.op[0].tolerance = 0.1;
    let mut r = feed(7);
    r.kind = MoveKind::Rapid;
    let s = Sample {
        mv: 0,
        p: [0.0, 0.0, 0.95],
    };
    assert_eq!(
        sample_levels(&c, std::slice::from_ref(&r), &s, 4),
        vec![0.0]
    );
    let (f, st) = path(&c, &[r], &[s], &[vec![1.0]], &tol()).expect("checks");
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].kind, f[0].line), (Kind::RapidGouge, Some(7)));
    assert_eq!((st.rapid_samples, st.below), (1, 0));
    assert!((st.min_rapid_margin + 0.05).abs() < 1e-9);
}
