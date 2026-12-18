//! MOLD-THREAD (CamCraftLabs#644): the examples of the issue on the test parts `boss` (a D12
//! boss, face F6, with a D3 hole, face F8, both along Z) and `hole` (a hole along Z, face F6).

mod common;

use common::data;
use findings::Severity;
use mold::Settings;
use mold::thread::parse_threads;

fn check(part: &str, threads: &str, pull: [f64; 3], parting: Option<f64>) -> mold::Check {
    let s = Settings {
        pull,
        parting,
        threads: parse_threads(threads).expect("threads"),
        ..Settings::default()
    };
    mold::check_file(&data(&format!("parts/{part}.brep.json")), &s).expect("check")
}

fn threads(c: &mold::Check) -> Vec<(Severity, String)> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-THREAD")
        .map(|f| (f.severity, f.what.clone()))
        .collect()
}

fn costly(c: &mold::Check) -> Vec<String> {
    threads(c)
        .into_iter()
        .filter(|(s, _)| *s == Severity::Costly)
        .map(|(_, w)| w)
        .collect()
}

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const SIDE: [f64; 3] = [1.0, 0.0, 0.0];

#[test]
fn an_internal_thread_needs_a_core() {
    let c = check("boss", "F8:3", UP, None);
    let f = costly(&c);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("unscrewing or collapsible core"), "{f:?}");
}

#[test]
fn an_external_thread_along_the_pull_needs_slides() {
    let c = check("boss", "F6:3", UP, None);
    let f = costly(&c);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("needs slides"), "{f:?}");
}

#[test]
fn an_external_thread_with_its_axis_in_the_parting_plane_is_free() {
    // The boss axis is the line x = 0, y = 0 along Z: in the parting plane x = 0 of pull +X.
    let c = check("boss", "F6:3", SIDE, Some(0.0));
    assert!(costly(&c).is_empty(), "{:?}", threads(&c));
    // Off that plane, the same thread needs slides.
    let off = check("boss", "F6:3", SIDE, Some(2.0));
    assert_eq!(costly(&off).len(), 1, "{:?}", threads(&off));
}

#[test]
fn a_fine_pitch_is_costly() {
    let f = costly(&check("boss", "F8:0.5", UP, None));
    assert!(f.iter().any(|w| w.contains("pitch of 0.5 mm")), "{f:?}");
    // 0.8 mm, 32 threads per inch, is the finest that passes.
    let f = costly(&check("boss", "F8:0.8", UP, None));
    assert!(!f.iter().any(|w| w.contains("pitch")), "{f:?}");
}

#[test]
fn a_thread_that_runs_into_a_face_is_a_note() {
    let t = threads(&check("boss", "F8:3", UP, None));
    assert!(
        t.iter()
            .any(|(s, w)| *s == Severity::Note && w.contains("no plain stop")),
        "{t:?}"
    );
}

#[test]
fn a_marked_thread_is_not_reported_again_as_an_undercut() {
    // Pulled along X, the hole along Z cannot leave the mold.
    let undercut = |c: &mold::Check| {
        c.report
            .findings
            .iter()
            .zip(&c.marks)
            .any(|(f, m)| f.rule_id == "MOLD-UNDERCUT" && m.faces.contains(&6))
    };
    let plain = check("hole", "", SIDE, None);
    assert!(undercut(&plain), "{:?}", plain.report.findings);
    let marked = check("hole", "F6:3", SIDE, None);
    assert!(!undercut(&marked), "{:?}", marked.report.findings);
    assert_eq!(costly(&marked).len(), 1);
}

#[test]
fn the_boss_with_its_hole_thread_gives_three_findings() {
    assert_eq!(threads(&check("boss", "F8:0.5", UP, None)).len(), 3);
}

#[test]
fn mold_make_refuses_a_thread_that_needs_a_core() {
    let s = mold::make::MakeSettings {
        check: Settings {
            threads: parse_threads("F8:3").expect("threads"),
            ..Settings::default()
        },
        process: "injection".into(),
        mold_material: None,
        machine: "tormach".into(),
        crucible: None,
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: "Box".into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        cavities: 1,
    };
    let e = mold::make_file(&data("parts/boss.brep.json"), &s).expect_err("refused");
    assert!(e.contains("MOLD-THREAD"), "{e}");
}

#[test]
fn bad_marks_are_refused() {
    let err = |text: &str| {
        let s = Settings {
            threads: parse_threads(text).expect("threads"),
            ..Settings::default()
        };
        mold::check_file(&data("parts/boss.brep.json"), &s).expect_err(text)
    };
    assert!(err("F99:1").contains("no face F99"));
    // A plane, the boss with its hole (outside with inside), and a cylinder with a plane.
    for mixed in ["F0:1", "F6,F8:3", "F8,F6:3", "F8,F0:3"] {
        assert!(err(mixed).contains("one cylinder"), "{mixed}");
    }
    assert!(err("F6:1;F6:1").contains("two threads"));
    for text in ["F8", "F8:0", "F8:-1", "F8:x", ":1"] {
        assert!(parse_threads(text).is_err(), "{text}");
    }
    assert_eq!(parse_threads("").expect("none"), Vec::new());
}
