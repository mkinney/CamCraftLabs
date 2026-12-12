//! Each cl-check rule has a seeded case whose rendered finding has every field.

use super::*;
use crate::case::{Op, Shape};
use crate::findings::{PathStats, StockStats};
use crate::report::{CaseReport, PathCheck, StockCheck, shared};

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

fn case() -> Case {
    Case {
        name: "seed".into(),
        nc: "seed.nc".into(),
        mesh: String::new(),
        camproj: None,
        stock_min: [0.0; 3],
        stock_max: [1.0; 3],
        stock_to_leave: 0.0,
        indexed: false,
        rtcp: None,
        table_pivot: None,
        op: vec![Op {
            name: "Rough".into(),
            tool: "EM".into(),
            tool_number: 1,
            shape: Shape::Flat,
            diameter: 6.0,
            corner_r: 0.0,
            stock_to_leave: 0.3,
            tolerance: 0.02,
            floor_z: 0.0,
        }],
    }
}

fn seed(kind: Kind) -> Finding {
    Finding {
        kind,
        op: if matches!(kind, Kind::SimGouge | Kind::Leftover) {
            String::new()
        } else {
            "Rough".into()
        },
        line: (!matches!(kind, Kind::SimGouge | Kind::Leftover)).then_some(42),
        at: [1.0, 2.0, -3.0],
        depth: 0.123,
        count: 7,
    }
}

fn origin(kind: Kind) -> Origin {
    if matches!(kind, Kind::SimGouge | Kind::Leftover) {
        Origin::Sim
    } else {
        Origin::Nc
    }
}

#[test]
fn every_rule_seeded_case_renders_all_fields() {
    let mut ids = std::collections::BTreeSet::new();
    for kind in ALL_KINDS {
        let f = seed(kind).to_shared(&case(), &tol(), origin(kind), "seed.nc");
        f.validate().unwrap();
        assert!(ids.insert(f.rule_id.clone()), "rule id used twice");
        assert!(f.suggestions.len() >= 2, "{}", f.rule_id);
        assert!(
            f.suggestions
                .iter()
                .any(|s| s.confidence == Confidence::Unsure),
            "{}: a tool that cannot be sure says so",
            f.rule_id
        );
        let t = findings::render_text(&f);
        let m = findings::render_markdown(std::slice::from_ref(&f));
        for out in [&t, &m] {
            assert!(out.contains(&f.rule_id), "{out}");
            assert!(out.contains(&f.what), "{out}");
            assert!(out.contains(&f.why.text), "{out}");
            assert!(out.contains(f.severity.label()), "{out}");
            let measured = if kind == Kind::AxisMismatch {
                "0.123 deg"
            } else {
                "0.123 mm"
            };
            assert!(out.contains(measured), "{out}");
            assert!(out.contains("docs/clcheck-report.md"), "{out}");
            assert!(out.contains("X1.000 Y2.000 Z-3.000"), "{out}");
            for s in &f.suggestions {
                assert!(out.contains(&s.fix) && out.contains(&s.trade_off), "{out}");
            }
        }
    }
    assert_eq!(ids.len(), ALL_KINDS.len());
}

#[test]
fn nc_finding_names_file_and_line_and_op() {
    let f = seed(Kind::Gouge).to_shared(&case(), &tol(), Origin::Nc, "seed.nc");
    assert_eq!(f.location.file.as_deref(), Some("seed.nc"));
    assert_eq!(f.location.line, Some(42));
    assert!(
        f.location
            .detail
            .as_deref()
            .unwrap()
            .contains("operation Rough")
    );
    assert!(findings::render_text(&f).contains("seed.nc:42"));
}

#[test]
fn cl_finding_names_the_move_not_an_nc_line() {
    let f = seed(Kind::Gouge).to_shared(&case(), &tol(), Origin::Cl, "seed.nc");
    assert_eq!(f.location.line, None);
    assert!(f.location.detail.as_deref().unwrap().contains("CL move 42"));
}

#[test]
fn limit_is_the_tolerance_that_decided() {
    let c = case();
    // The operation's own path tolerance (0.02) is larger than the gouge tolerance (0.01).
    let g = seed(Kind::Gouge).to_shared(&c, &tol(), Origin::Nc, "seed.nc");
    assert_eq!(g.why.limit.as_deref(), Some("0.020 mm"));
    let r = seed(Kind::RapidGouge).to_shared(&c, &tol(), Origin::Nc, "seed.nc");
    assert_eq!(r.why.limit.as_deref(), Some("0.010 mm"));
    let s = seed(Kind::SimGouge).to_shared(&c, &tol(), Origin::Sim, "seed.nc");
    assert_eq!(s.location.file, None);
    assert_eq!(s.why.limit.as_deref(), Some("0.100 mm"));
}

#[test]
fn axis_mismatch_reports_degrees_and_its_nc_line() {
    let f = seed(Kind::AxisMismatch).to_shared(&case(), &tol(), Origin::Nc, "seed.nc");
    assert_eq!(f.rule_id, "CLCHECK-AXIS-MISMATCH");
    assert_eq!(f.location.line, Some(42));
    assert_eq!(
        f.why.measured.as_deref(),
        Some("0.123 deg from the CL tool axis")
    );
    assert_eq!(f.why.limit.as_deref(), Some("0.010 deg"));
    assert!(
        f.location
            .detail
            .as_deref()
            .unwrap()
            .contains("axis error at")
    );
}

#[test]
fn rapid_gouge_is_the_most_serious() {
    assert_eq!(
        seed(Kind::RapidGouge)
            .to_shared(&case(), &tol(), Origin::Nc, "seed.nc")
            .severity,
        Severity::Unsafe
    );
}

#[test]
fn report_gathers_all_checks_most_serious_first() {
    let r = CaseReport {
        case: "seed".into(),
        nc: Some(PathCheck {
            stats: PathStats::default(),
            findings: vec![seed(Kind::StockToLeave), seed(Kind::RapidGouge)],
            seconds: 0.0,
        }),
        cl: None,
        sim: Some(StockCheck {
            rewritten_lines: Vec::new(),
            stats: StockStats::default(),
            findings: vec![seed(Kind::SimGouge)],
            sim_seconds: 0.0,
            compare_seconds: 0.0,
        }),
        errors: Vec::new(),
    };
    let list = shared(&r, &case(), &tol());
    let ids: Vec<&str> = list.iter().map(|f| f.rule_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "CLCHECK-RAPID-GOUGE",
            "CLCHECK-SIM-GOUGE",
            "CLCHECK-STOCK-TO-LEAVE"
        ]
    );
    let json = findings::Report::new(list).to_json().unwrap();
    assert!(findings::Report::from_json(&json).is_ok());
}

/// docs/tools/findings.md shows this rendering; the test keeps the two the same.
#[test]
fn readme_example_is_current() {
    let f = Finding {
        kind: Kind::RapidGouge,
        op: "Rough".into(),
        line: Some(42),
        at: [12.5, 3.0, -1.2],
        depth: 0.8,
        count: 3,
    };
    let text = findings::render_text(&f.to_shared(&case(), &tol(), Origin::Nc, "part.nc"));
    let readme = include_str!("../../../docs/tools/findings.md");
    assert!(
        readme.contains(text.trim_end()),
        "docs/tools/findings.md example of cl-check is out of date; it should be:\n{text}"
    );
}
