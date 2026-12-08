//! The seeded faults of CamCraftLabs#23, on the own sample case in
//! pilot/clcheck/multiaxis (a ball-nose tool tilted away from a wall).

use std::path::{Path, PathBuf};

use super::*;
use crate::multiaxis::case::{self, Case};
use crate::multiaxis::program;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("cases")
}

fn load() -> (Case, String) {
    let d = dir();
    let case =
        Case::parse(&std::fs::read_to_string(d.join("case.toml")).expect("case")).expect("parse");
    let nc = std::fs::read_to_string(d.join("wall.nc")).expect("nc");
    (case, nc)
}

/// The program with line `n` (1-based) replaced.
fn with_line(nc: &str, n: usize, text: &str) -> String {
    nc.lines()
        .enumerate()
        .map(|(i, l)| if i + 1 == n { text } else { l })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn run(nc: &str) -> Output {
    let (case, _) = load();
    case::run_with(&case, &dir(), nc).expect("run")
}

/// Line 8 of the sample is the cutting move.
const CUT: usize = 8;

fn summary(o: &Output) -> Vec<(usize, Kind, String, String)> {
    o.findings
        .iter()
        .map(|f| (f.line, f.kind, f.obstacle.clone(), f.piece.clone()))
        .collect()
}

#[test]
fn the_clean_program_has_no_findings() {
    let (_, nc) = load();
    let o = run(&nc);
    assert!(o.findings.is_empty(), "{:#?}", summary(&o));
    assert!(
        o.stats.poses > 40,
        "the cut and the retract are sampled: {}",
        o.stats.poses
    );
}

#[test]
fn a_tilted_gouge_is_caught_at_its_line() {
    // The post writes the lean the wrong way (A20 for A-20): the flutes go into the wall.
    let (_, nc) = load();
    let o = run(&with_line(&nc, CUT, "G01 X20. Y2.024 Z0. A20. F500."));
    let s = summary(&o);
    assert_eq!(s[0].0, CUT, "{s:#?}");
    assert_eq!(
        (s[0].1, s[0].2.as_str(), s[0].3.as_str()),
        (Kind::Gouge, "part", "flutes")
    );
    assert!(o.findings[0].depth > 1.0, "{}", o.findings[0].depth);
    assert!(
        s.iter().all(|f| f.0 >= CUT),
        "nothing before the faulty line: {s:#?}"
    );
    assert!(!s.iter().any(|f| f.1 == Kind::HolderPart && f.0 < CUT));
}

#[test]
fn a_holder_touch_is_caught_while_the_flutes_stay_clear() {
    // A-5 with the tip moved to keep the ball 0.05 off the wall: the flutes are
    // fine, but the 20 mm holder, higher up, goes into the wall.
    let (_, nc) = load();
    let o = run(&with_line(&nc, CUT, "G01 X20. Y2.789 Z0. A-5. F500."));
    let s = summary(&o);
    assert_eq!(s[0].0, CUT, "{s:#?}");
    assert_eq!(
        (s[0].1, s[0].2.as_str(), s[0].3.as_str()),
        (Kind::HolderPart, "part", "holder")
    );
    assert!(!s.iter().any(|f| f.1 == Kind::Gouge), "{s:#?}");
    assert!(s.iter().all(|f| f.0 >= CUT), "{s:#?}");
}

#[test]
fn a_fixture_touch_is_caught_and_a_rapid_into_it_is_marked() {
    // The cut runs on to X30: the ball (r 3) goes into the clamp that starts at X32.
    let (_, nc) = load();
    let o = run(&with_line(&nc, CUT, "G01 X30. Y2.024 Z0. F500."));
    let s = summary(&o);
    assert_eq!(s[0].0, CUT, "{s:#?}");
    let first = &o.findings[0];
    assert_eq!(
        (first.kind, first.obstacle.as_str(), first.piece.as_str()),
        (Kind::FixtureTouch, "clamp", "flutes")
    );
    assert!(!first.rapid);
    assert!(
        !s.iter().any(|f| f.1 == Kind::Gouge),
        "the wall itself is not gouged: {s:#?}"
    );
    // The retract at line 10 is a rapid that passes the clamp too.
    let rapid = o
        .findings
        .iter()
        .find(|f| f.line == 10)
        .expect("rapid finding");
    assert!(rapid.rapid && rapid.kind == Kind::FixtureTouch);
}

#[test]
fn stock_only_matters_to_the_holder_not_the_flutes() {
    // The stock reaches Y4 and the ball (centre 3.05 off the wall) sits in it:
    // cutting stock is the job, so the clean cut reports no stock finding.
    let (_, nc) = load();
    let o = run(&with_line(&nc, CUT, "G01 X20. Y2.024 Z0. F500."));
    assert!(!summary(&o).iter().any(|f| f.1 == Kind::HolderStock));
    // A tool that stands upright at the wall: its holder (r 10) is inside the stock block.
    let up = "G01 X20. Y3.05 Z0. A0. F500.";
    let o = run(&with_line(&nc, CUT, up));
    let s = summary(&o);
    assert!(
        s.iter()
            .any(|f| f.0 == CUT && f.1 == Kind::HolderStock && f.2 == "stock"),
        "{s:#?}"
    );
    assert!(
        s.iter().any(|f| f.0 == CUT && f.1 == Kind::HolderPart),
        "{s:#?}"
    );
}

#[test]
fn findings_merge_per_line_obstacle_and_piece_with_the_worst_depth() {
    let (_, nc) = load();
    let o = run(&with_line(&nc, CUT, "G01 X20. Y2.024 Z0. A20. F500."));
    let g: Vec<_> = o
        .findings
        .iter()
        .filter(|f| f.line == CUT && f.kind == Kind::Gouge)
        .collect();
    assert_eq!(g.len(), 1, "one finding for the whole block");
    assert!(g[0].samples > 5);
    // The worst depth is at a sample where the flutes are well inside the wall
    // (the ball alone is 3 deep once the axis crosses the face).
    assert!(g[0].depth > 3.0, "{}", g[0].depth);
    assert!(
        g[0].axis[1] < -0.1,
        "the worst pose leans into the wall: {:?}",
        g[0].axis
    );
}

#[test]
fn a_coarse_chord_tolerance_misses_nothing_the_fine_one_finds_here() {
    // The fault is large, so the sampling does not hide it; and a bounded
    // budget says that it coarsened.
    let (_, nc) = load();
    let faulty = with_line(&nc, CUT, "G01 X20. Y2.024 Z0. A20. F500.");
    let (mut case, _) = load();
    case.tolerance.budget = 30;
    let o = case::run_with(&case, &dir(), &faulty).expect("run");
    assert!(o.stats.coarsened.is_some_and(|f| f > 1.0));
    assert!(
        o.findings
            .iter()
            .any(|f| f.line == CUT && f.kind == Kind::Gouge)
    );
    assert!(o.stats.poses <= 30, "{}", o.stats.poses);
}

/// A floor part: a 20 mm box, top face at z=0, and a case on it.
fn floor_case(tip_z: f64, flute: f64, nc: &str) -> Output {
    let (mut case, _) = load();
    case.tool.flute_len = flute;
    case.tool.kind = crate::multiaxis::shapes::CutterKind::FlatEnd;
    let d = std::env::temp_dir().join(format!("cl-check-floor-{}-{tip_z}", std::process::id()));
    std::fs::create_dir_all(&d).expect("dir");
    std::fs::copy(dir().join("tilthead.mch"), d.join(&case.machine)).expect("mch");
    let obj = crate::multiaxis::shapes::tests::box_obj([-10.0, -10.0, -20.0], [10.0, 10.0, 0.0]);
    std::fs::write(d.join(&case.part), obj).expect("obj");
    case.stock = None;
    case.fixture.clear();
    let o = case::run_with(&case, &d, nc).expect("run");
    let _ = std::fs::remove_dir_all(&d);
    o
}

#[test]
fn a_tip_touching_a_floor_is_not_a_gouge_but_a_tool_inside_the_part_is() {
    // Upright tool (A0 B0), tip on the floor and 0.002 into it: no finding.
    for z in [0.0, -0.002] {
        let o = floor_case(z, 10.0, &format!("G0 X0 Y0 Z{z} A0 B0\nG1 X1 F100\n"));
        assert!(
            !o.findings.iter().any(|f| f.kind == Kind::Gouge),
            "z {z}: {:#?}",
            summary(&o)
        );
    }
    // Wholly inside (flutes 4 long, 10 below the face): found through `sunk`.
    let o = floor_case(-10.0, 4.0, "G0 X0 Y0 Z-10 A0 B0\nG1 X1 F100\n");
    assert!(
        o.findings.iter().any(|f| f.kind == Kind::Gouge),
        "{:#?}",
        summary(&o)
    );
}

type Edit = fn(&mut Case);

#[test]
fn tolerances_that_are_not_finite_and_positive_are_refused() {
    let (case, nc) = load();
    let bad: [(&str, Edit); 7] = [
        ("max_step", |c| c.tolerance.max_step = 0.0),
        ("chord", |c| c.tolerance.chord = -1.0),
        ("gouge", |c| c.tolerance.gouge = f64::NAN),
        ("clearance", |c| c.tolerance.clearance = f64::INFINITY),
        ("budget", |c| c.tolerance.budget = 0),
        ("chord", |c| c.tolerance.chord = 0.0),
        ("max_step", |c| c.tolerance.max_step = f64::NAN),
    ];
    for (name, f) in bad {
        let mut c = case.clone();
        f(&mut c);
        let e = case::run_with(&c, &dir(), &nc).expect_err(name).to_string();
        assert!(e.contains(name) && e.contains("tolerance"), "{name}: {e}");
    }
}

#[test]
fn a_budget_that_cannot_be_met_is_an_error() {
    let (mut case, nc) = load();
    case.tolerance.budget = 1;
    let e = case::run_with(&case, &dir(), &nc)
        .expect_err("budget")
        .to_string();
    assert!(e.contains("more than 1 poses"), "{e}");
}

#[test]
fn plan_keeps_limits_that_fit_and_reports_the_factor_of_those_that_do_not() {
    let (case, nc) = load();
    let kin =
        Kinematics::from_mch(&std::fs::read_to_string(dir().join("tilthead.mch")).expect("mch"))
            .expect("kin");
    let w = program::read(&nc, &kin).expect("read");
    let lim = Limits {
        tolerance: 0.01,
        max_step: 1.0,
        reach: 70.0,
    };
    let n = count(&w, &lim);
    assert_eq!(plan(&w, lim, n).expect("fits"), (lim, None));
    let (l, f) = plan(&w, lim, n / 2).expect("coarser");
    assert!(f.is_some_and(|f| f > 1.0) && l.max_step > lim.max_step);
    assert!(count(&w, &l) <= n / 2);
    let _ = case;
}
