//! The catalog runner and the triage on own, invented case files
//! (CamCraftLabs#23, #95): a synthetic case in a temp directory proves the
//! whole run - machine, program, project shapes, part mesh, stock fit and
//! fixtures - without any CamCraft file, so the crate is self-contained.

use std::path::Path;

use super::*;
use crate::multiaxis::check::Kind;
use crate::multiaxis::shapes;

const MCH: &str = r#"{"kinematics":{"default":{"parts":[{"id":"b","type":"table","parts":[
    {"id":"z","name":"Z","type":"linear","parts":[{"id":"h","type":"head"}]}]}]}}}"#;

const NC: &str = "G90 G17\n(OPERATION: Cut - X)\nG0 X0 Y0 Z5\nG1 Z0.5 F100\n";

fn camproj(stock: &str) -> String {
    let mut entities = String::from(
        r#"{ "kind": "tool", "name": "T", "tool": { "kind": "ball_nose",
        "diameter": 6.0, "flute_len": 20.0, "shank_d": 6.0, "shank_len": 20.0 } }"#,
    );
    if !stock.is_empty() {
        entities.push(',');
        entities.push_str(stock);
    }
    let mut s = String::from(r#"{"entities":["#);
    s.push_str(&entities);
    s.push_str(r#"],"machine":{"machine":{}}}"#);
    s
}

fn case_toml(fixture: &str) -> String {
    format!(
        r#"[[case]]
name = "synthetic"
machine = "m.mch"
nc = "cut.nc"
camproj = "syn.camproj"
part = "part.obj"
tool = "T"

[case.tolerance]
gouge = 0.01
clearance = 0.1
chord = 0.01
max_step = 1.0
budget = 1000
{fixture}"#
    )
}

/// A dir with the synthetic case, removed after `f` runs. `name` keeps the
/// dirs of the parallel tests apart.
fn scratch<T>(name: &str, f: impl FnOnce(&Path) -> T) -> T {
    let dir = std::env::temp_dir().join(format!("cl-check-catalog-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(dir.join("m.mch"), MCH).expect("mch");
    std::fs::write(dir.join("cut.nc"), NC).expect("nc");
    std::fs::write(dir.join("syn.camproj"), camproj("")).expect("camproj");
    std::fs::write(
        dir.join("part.obj"),
        shapes::tests::box_obj([-10.0, -10.0, -10.0], [10.0, 10.0, 0.0]),
    )
    .expect("obj");
    let out = f(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    out
}

#[test]
fn a_synthetic_catalog_case_runs_clean() {
    scratch("clean", |dir| {
        let cat = Catalog::parse(&case_toml("")).expect("parse");
        assert_eq!(cat.cases.len(), 1);
        let c = &cat.cases[0];
        assert_eq!(c.rtcp, None);
        assert!(c.fixture.is_empty());
        assert_eq!(c.tolerance.budget, 1000);
        let out = run(dir, c).expect("run");
        assert_eq!(out.stats.moves, 2);
        assert!(out.stats.poses >= 2, "{}", out.stats.poses);
        assert!(out.findings.is_empty(), "{:?}", out.findings);
    });
}

#[test]
fn a_seeded_move_is_caught_at_its_line_by_run_with() {
    scratch("seeded", |dir| {
        let cat = Catalog::parse(&case_toml("")).expect("parse");
        let c = &cat.cases[0];
        let nc = NC.replace("G1 Z0.5 F100", "G1 Z-2. F100");
        let out = run_with(dir, c, &nc).expect("run");
        assert_eq!(out.findings.len(), 1, "{:?}", out.findings);
        let f = &out.findings[0];
        assert_eq!(f.kind, Kind::Gouge);
        assert_eq!(f.line, 4);
        assert!(!f.rapid);
        assert_eq!(
            (f.op.as_str(), f.obstacle.as_str(), f.piece.as_str()),
            ("Cut", "part", "flutes")
        );
        assert!(f.depth > 1.0, "{}", f.depth);
    });
}

#[test]
fn a_fixture_of_the_case_is_checked_and_a_move_into_it_is_caught() {
    let fixture = r#"
[[case.fixture]]
name = "clamp"
shape = "box"
min = [14.0, -1.0, -1.0]
max = [16.0, 1.0, 1.0]
"#;
    scratch("fixture", |dir| {
        let cat = Catalog::parse(&case_toml(fixture)).expect("parse");
        let c = &cat.cases[0];
        assert_eq!(c.fixture.len(), 1);
        // The clean program stays clear of the clamp.
        let out = run(dir, c).expect("run");
        assert!(out.findings.is_empty(), "{:?}", out.findings);
        // The seeded move runs the ball (r 3) into the clamp.
        let nc = NC.replace("G1 Z0.5 F100", "G1 X15. Y0. Z0.5 F100");
        let out = run_with(dir, c, &nc).expect("run");
        assert_eq!(out.findings.len(), 1, "{:?}", out.findings);
        let f = &out.findings[0];
        assert_eq!(f.kind, Kind::FixtureTouch);
        assert_eq!(
            (f.line, f.op.as_str(), f.obstacle.as_str(), f.piece.as_str()),
            (4, "Cut", "clamp", "flutes")
        );
    });
}

#[test]
fn the_stock_fit_must_reproduce_the_project_stock() {
    scratch("stock", |dir| {
        let mut cat = Catalog::parse(&case_toml("")).expect("parse");
        cat.cases[0].stock = Some(StockFit {
            fit: "box".into(),
            margin: 0.0,
            axis: None,
        });
        // The project states a 99 mm stock; the fit of the part gives 20 mm.
        std::fs::write(
            dir.join("syn.camproj"),
            camproj(r#"{ "kind": "stock", "stock": { "box": { "dx": 99.0, "dy": 20.0, "dz": 20.0 } } }"#),
        )
        .expect("camproj");
        let e = run(dir, &cat.cases[0]).expect_err("mismatch").to_string();
        assert!(
            e.contains("the project stock is 99 dx, the fit gives 20"),
            "{e}"
        );
        // A cylinder stock needs its axis stated.
        cat.cases[0].stock = Some(StockFit {
            fit: "cylinder".into(),
            margin: 0.0,
            axis: None,
        });
        let e = run(dir, &cat.cases[0]).expect_err("axis").to_string();
        assert!(e.contains("a cylinder stock needs axis"), "{e}");
        cat.cases[0].stock = Some(StockFit {
            fit: "sphere".into(),
            margin: 0.0,
            axis: None,
        });
        let e = run(dir, &cat.cases[0]).expect_err("fit").to_string();
        assert!(e.contains("unknown stock fit"), "{e}");
    });
}

#[test]
fn the_case_and_triage_files_refuse_what_they_do_not_know() {
    let e = Catalog::parse("[[case]]\nname = 'x'\ngoug = 1\n")
        .expect_err("key")
        .to_string();
    assert!(e.contains("catalog:") && e.contains("goug"), "{e}");
    let e = Triage::parse("[[finding]]\ncase = 'x'\n")
        .expect_err("missing")
        .to_string();
    assert!(e.contains("triage:"), "{e}");
    let t = Triage::parse("").expect("empty");
    assert!(t.findings.is_empty());
}

fn finding(op: &str, piece: &str) -> Finding {
    Finding {
        kind: Kind::Gouge,
        line: 8,
        op: op.into(),
        rapid: false,
        obstacle: "part".into(),
        piece: piece.into(),
        depth: 0.02,
        tip: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        samples: 1,
    }
}

#[test]
fn triage_splits_findings_and_entries_in_both_directions() {
    let t = Triage::parse(
        "[[finding]]\ncase = 'a'\nkind = 'gouge'\nop = 'Cut'\nobstacle = 'part'\npiece = 'flutes'\nreason = 'r'\n\
         [[finding]]\ncase = 'a'\nkind = 'gouge'\nop = 'Old'\nobstacle = 'part'\npiece = 'flutes'\nreason = 'r'\n"
    )
    .expect("parse");
    let findings = [finding("Cut", "flutes"), finding("Other", "flutes")];
    let (untriaged, stale) = t.split("a", &findings);
    assert_eq!(untriaged.len(), 1);
    assert_eq!(untriaged[0].op, "Other");
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].op, "Old");
    // Another case matches nothing: every finding is untriaged, no entry stale.
    let (untriaged, stale) = t.split("b", &findings);
    assert_eq!(untriaged.len(), 2);
    assert!(stale.is_empty());
}

#[test]
fn a_triage_depth_bound_leaves_a_deeper_finding_untriaged() {
    let t = Triage::parse(
        "[[finding]]\ncase = 'a'\nkind = 'gouge'\nop = 'Cut'\nobstacle = 'part'\npiece = 'flutes'\nmax_depth = 0.02\nreason = 'r'\n",
    )
    .expect("parse");
    assert_eq!(t.findings[0].max_depth, Some(0.02));
    let mut shallow = finding("Cut", "flutes");
    shallow.depth = 0.02;
    let mut deep = finding("Cut", "flutes");
    deep.depth = 0.03;
    let both = [shallow, deep.clone()];
    let (untriaged, stale) = t.split("a", &both);
    assert_eq!(untriaged.len(), 1);
    assert!((untriaged[0].depth - 0.03).abs() < 1e-12);
    assert!(stale.is_empty());
    // An entry whose bound no finding reaches is stale, so the record stays honest.
    let only_deep = [deep.clone()];
    let (untriaged, stale) = t.split("a", &only_deep);
    assert_eq!(untriaged.len(), 1);
    assert_eq!(stale.len(), 1);
}
