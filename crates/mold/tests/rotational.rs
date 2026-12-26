//! Rotational molding (CamCraftLabs#618): the closed hollow box of the issue, 400 x 300 x 200 mm
//! with a 4 mm wall, fails with R2 corners and a hollow rib 10 mm wide (2.5 x the wall) and passes
//! the ROTO-* rules with R8 corners, a rib 20 mm wide (5 x) and a domed top; the process takes
//! HDPE and LDPE only, runs no gate, runner, shot, clamp or weld-line rule, and `mold make`
//! refuses it.

mod common;
mod roto_shapes;

use mold::check::Check;
use mold::rotational::{self, PART_RULES, make_refused};
use mold::settings::{Settings, process_and_material};
use roto_shapes::hollow_box;
use std::collections::BTreeSet;

fn settings() -> Settings {
    Settings {
        process: rotational::PROCESS.into(),
        material: "hdpe".into(),
        // The mold splits at half height: the top half leaves up, the bottom half down.
        parting: Some(100.0),
        ..Settings::default()
    }
}

fn rules(c: &Check) -> BTreeSet<String> {
    c.report
        .findings
        .iter()
        .map(|f| f.rule_id.clone())
        .collect()
}

fn roto(c: &Check) -> Vec<String> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id.starts_with("ROTO-"))
        .map(|f| format!("{} {} | {:?}", f.rule_id, f.what, f.why.measured))
        .collect()
}

#[test]
fn the_failing_box_has_tight_corners_and_a_narrow_rib() {
    let b = hollow_box(2.0, 10.0, 0.0);
    let c = mold::check("fail-box", &b, &settings()).expect("check");
    let got = rules(&c);
    let wall = c.nominal_wall.expect("a wall");
    assert!((wall - 4.0).abs() < 0.3, "nominal wall {wall}");
    for want in ["ROTO-CORNER", "ROTO-PASSAGE", "ROTO-PANEL"] {
        assert!(got.contains(want), "{want} missing: {:?}", roto(&c));
    }
    for not in ["ROTO-WALL", "ROTO-BOSS", "ROTO-ANGLE", "MOLD-UNDERCUT"] {
        assert!(!got.contains(not), "{not}: {:?}", roto(&c));
    }
    let passage: Vec<_> = c
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "ROTO-PASSAGE")
        .collect();
    assert_eq!(passage.len(), 1, "{:?}", roto(&c));
    let across = passage[0].why.measured.clone().unwrap_or_default();
    assert!(
        across.starts_with("10.0"),
        "the rib is 10 mm across: {across}"
    );
    let corner = c
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "ROTO-CORNER" && f.what.contains("R2.00"));
    assert!(corner.is_some(), "{:?}", roto(&c));
    // The flat top and bottom are noted; the 196 mm high sides are not.
    let panels = c
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "ROTO-PANEL")
        .count();
    assert_eq!(panels, 2, "{:?}", roto(&c));
    for f in &c.report.findings {
        f.validate().expect("finding form");
    }
    assert_eq!(c.marks.len(), c.report.findings.len());
}

#[test]
fn the_passing_box_raises_no_rotational_rule() {
    let b = hollow_box(8.0, 20.0, 10.0);
    let c = mold::check("pass-box", &b, &settings()).expect("check");
    assert!(roto(&c).is_empty(), "{:?}", roto(&c));
    // Its square sides still get the draft rule of the injection check, reused unchanged; the
    // issue's box gives no draft. Nothing else fires.
    let other: BTreeSet<String> = rules(&c)
        .into_iter()
        .filter(|r| r != "MOLD-DRAFT")
        .collect();
    assert!(other.is_empty(), "{other:?}");
    assert!(c.hints.is_empty());
}

#[test]
fn every_finding_of_the_check_is_a_rule_of_the_process() {
    let row = rotational::row().expect("row");
    for b in [hollow_box(2.0, 10.0, 0.0), hollow_box(8.0, 20.0, 10.0)] {
        let c = mold::check("box", &b, &settings()).expect("check");
        for r in rules(&c) {
            assert!(row.rules.contains(&r), "{r} is not a rule of the process");
        }
    }
    for r in PART_RULES {
        assert!(row.rules.iter().any(|x| x == r), "{r}");
    }
    for left_out in [
        "MOLD-GATE",
        "MOLD-RUNNER",
        "MOLD-SHOT",
        "MOLD-CLAMP",
        "MOLD-WELD",
        "MOLD-SPRUE",
    ] {
        assert!(!row.rules.iter().any(|x| x == left_out), "{left_out}");
    }
}

#[test]
fn a_hinge_mark_is_refused_for_rotational_molding() {
    let b = hollow_box(8.0, 20.0, 10.0);
    let s = Settings {
        hinges: vec![vec![0]],
        ..settings()
    };
    let e = mold::check("box", &b, &s).expect_err("a hinge mark is refused");
    assert!(e.contains("hinge marks are for injection molding"), "{e}");
}

/// CamCraftLabs#1415: as for injection molding, the error names the face.
#[test]
fn a_texture_face_that_the_part_does_not_have_is_named() {
    let b = hollow_box(8.0, 20.0, 10.0);
    let s = |face: usize| Settings {
        texture_depth: Some(0.05),
        texture_faces: vec![face],
        ..settings()
    };
    let e = mold::check("box", &b, &s(999)).expect_err("unknown texture face");
    assert_eq!(e, "texture face F999 is not a face of the part");
    assert!(mold::check("box", &b, &s(0)).is_ok());
}

#[test]
fn a_thread_mark_is_refused_for_rotational_molding() {
    let b = hollow_box(8.0, 20.0, 10.0);
    let s = Settings {
        threads: mold::thread::parse_threads("F0:1.5").expect("thread"),
        ..settings()
    };
    let e = mold::check("box", &b, &s).expect_err("a thread mark is refused");
    assert!(
        e.contains("MOLD-THREAD checks injection molding only"),
        "{e}"
    );
}

#[test]
fn a_solid_boss_is_refused_for_rotational_molding() {
    let b = machinability::reader::load(&common::data("parts/boss.brep.json")).expect("boss part");
    let c = mold::check("boss", &b, &settings()).expect("check");
    assert!(rules(&c).contains("ROTO-BOSS"), "{:?}", roto(&c));
}

#[test]
fn the_process_takes_hdpe_and_ldpe_only() {
    assert_eq!(
        process_and_material(Some("rotational"), None).expect("default"),
        ("rotational".into(), "hdpe".into())
    );
    assert_eq!(
        process_and_material(Some("Rotational"), Some("LDPE")).expect("ldpe"),
        ("rotational".into(), "ldpe".into())
    );
    for bad in ["pp", "abs", "aluminium-a356"] {
        let e = process_and_material(Some("rotational"), Some(bad)).expect_err(bad);
        assert!(e.contains("takes hdpe, ldpe"), "{e}");
    }
}

#[test]
fn mold_make_refuses_rotational_molding() {
    let b = hollow_box(8.0, 20.0, 10.0);
    let s = mold::make::MakeSettings {
        cavities: 1,
        check: settings(),
        process: rotational::PROCESS.into(),
        mold_material: None,
        machine: String::new(),
        crucible: None,
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: "pass-box".into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    };
    let e = mold::make::make("pass-box", &b, &s).expect_err("refused");
    assert_eq!(e, make_refused());
    assert!(e.contains("does not make a rotational mold") && e.contains("no gate, runner"));
}
