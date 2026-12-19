//! The example of CamCraftLabs#616: a block 40 x 40 x 30 with a blind tap drill hole for 1/4-20
//! (D5.105, No. 7 drill), full thread 12.7 mm (2 x the diameter), at three depths.

use super::*;
use crate::analysis::analyze;
use crate::brep::Brep;
use crate::geom::V;
use crate::reader;
use crate::taproom::{TapKind, clearance};
use findings::Severity;
use std::f64::consts::PI;

/// The 1/4-20 tap drill, No. 7: 0.2010 inch.
const DRILL: f64 = 0.2010 * 25.4;

/// `deep_hole` (a 40 x 40 x 30 block with a D4 blind hole from z 6 to 30) with the hole made
/// D5.105 and `depth` mm deep.
fn part(depth: f64) -> Brep {
    let path = format!(
        "{}/../../data/machinability/parts/deep_hole.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut b = reader::load(&path).unwrap_or_else(|e| panic!("{e}"));
    let (r0, r) = (2.0, DRILL / 2.0);
    let floor = 30.0 - depth;
    let fix = |v: &mut V| {
        let rad = v[0].hypot(v[1]);
        let on_floor = (v[2] - 6.0).abs() < 1e-6 && rad < r0 + 1e-3;
        if (rad - r0).abs() < 1e-3 || on_floor {
            v[0] *= r / r0;
            v[1] *= r / r0;
        }
        if on_floor {
            v[2] = floor;
        }
    };
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(fix);
        match f.kind.as_str() {
            "cylinder" => {
                f.radius = Some(r);
                f.origin = Some([0.0, 0.0, floor]);
                f.area = 2.0 * PI * r * depth;
            }
            "plane" if f.origin.is_some_and(|o| (o[2] - 6.0).abs() < 1e-6) => {
                f.origin = Some([0.0, 0.0, floor]);
                f.area = PI * r * r;
            }
            "plane" if f.normal[2] > 0.9999 => f.area -= PI * (r * r - r0 * r0),
            _ => {}
        }
    }
    for e in &mut b.edges {
        fix(&mut e.a);
        fix(&mut e.b);
        fix(&mut e.mid);
    }
    b.volume = 40.0 * 40.0 * 30.0 - PI * r * r * depth;
    b
}

fn rate(depth: f64, s: &Settings) -> crate::Analysis {
    analyze("tapped", &part(depth), s).unwrap_or_else(|e| panic!("{e}"))
}

fn confirmed() -> Settings {
    Settings {
        tapped: vec!["1/4-20".into()],
        ..Settings::default()
    }
}

/// The MACH-THREAD findings: severity, what and why.
fn thread_findings(a: &crate::Analysis) -> Vec<(Severity, String)> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-THREAD")
        .map(|f| (f.severity, format!("{} | {}", f.what, f.why.text)))
        .collect()
}

#[test]
fn the_tap_drill_hole_is_proposed_by_thread_and_an_unconfirmed_match_costs_no_points() {
    let a = rate(16.0, &Settings::default());
    assert_eq!(a.tapped.len(), 1, "{:?}", a.tapped);
    let t = &a.tapped[0];
    assert_eq!(t.thread, "1/4-20");
    assert_eq!(t.from, FROM_GEOMETRY);
    assert!(!t.confirmed);
    assert_eq!(t.text, "looks like a tap drill for 1/4-20 (1 hole)");
    assert!(t.holes[0].blind);
    assert!((t.holes[0].depth - 16.0).abs() < 1e-6, "{:?}", t.holes);
    // A proposal only: no finding and no points.
    assert!(thread_findings(&a).is_empty());
    assert!(!a.deductions.iter().any(|d| d.rule_id == "MACH-THREAD"));
    assert!(!a.checks.iter().any(|c| c.to_lowercase().contains("thread")));
    // The same hole confirmed is checked and costs points.
    let c = rate(16.0, &confirmed());
    assert!(c.deductions.iter().any(|d| d.rule_id == "MACH-THREAD"));
    assert!(c.score < a.score, "{} {}", c.score, a.score);
}

#[test]
fn a_confirmed_blind_thread_16_mm_deep_fails_even_with_a_bottoming_tap() {
    let a = rate(16.0, &confirmed());
    let t = &a.tapped[0];
    assert!(t.confirmed);
    assert_eq!(
        t.text,
        "tap drill for 1/4-20 (1 hole): confirmed, checked as a thread"
    );
    let h = &t.holes[0];
    assert!((h.thread_depth - 12.7).abs() < 1e-9, "{h:?}");
    // 16 - 10.2 and 16 - 5.8: neither tap gives the 12.7 mm full thread.
    assert!((h.plug.unwrap_or(0.0) - 5.8).abs() < 1e-6, "{h:?}");
    assert!((h.bottoming.unwrap_or(0.0) - 10.2).abs() < 1e-6, "{h:?}");
    let f = thread_findings(&a);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, Severity::Costly);
    assert!(
        f[0].1
            .contains("3.3 mm of room below the thread: too little even for a bottoming tap")
            && f[0]
                .1
                .contains("5.8 mm with a plug tap, 10.2 mm with a bottoming tap"),
        "{f:?}"
    );
    let found = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MACH-THREAD");
    assert!(found.is_some_and(|f| {
        f.location
            .detail
            .as_deref()
            .is_some_and(|d| d.contains("a confirmed tap drill match"))
    }));
}

#[test]
fn a_confirmed_blind_thread_19_mm_deep_takes_a_bottoming_tap_only() {
    let a = rate(19.0, &confirmed());
    let f = thread_findings(&a);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, Severity::Note);
    assert!(f[0].1.contains("a bottoming tap only"), "{f:?}");
}

#[test]
fn a_confirmed_blind_thread_23_mm_deep_passes_with_a_plug_tap() {
    let a = rate(23.0, &confirmed());
    assert!(thread_findings(&a).is_empty(), "{:?}", thread_findings(&a));
    let h = &a.tapped[0].holes[0];
    // 23 - 10.2 = 12.8: a plug tap gives the whole 12.7 mm full thread.
    assert!((h.plug.unwrap_or(0.0) - 12.7).abs() < 1e-9, "{h:?}");
    assert!(a.checks.iter().any(|c| c.to_lowercase().contains("thread")));
}

#[test]
fn a_thread_the_hole_feature_names_is_used_without_a_proposal() {
    let b = part(16.0);
    let face = b
        .faces
        .iter()
        .find(|f| f.kind == "cylinder")
        .map(|f| f.id)
        .unwrap_or_else(|| panic!("no hole wall"));
    let s = Settings {
        hole_threads: vec![NamedThread {
            face,
            thread: "1/4-20 UNC".into(),
        }],
        ..Settings::default()
    };
    let a = analyze("tapped", &b, &s).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(a.tapped.len(), 1, "{:?}", a.tapped);
    let t = &a.tapped[0];
    assert_eq!((t.from.as_str(), t.confirmed), (FROM_FEATURE, true));
    assert_eq!(t.thread, "1/4-20 UNC");
    assert!(!a.tapped.iter().any(|t| t.from == FROM_GEOMETRY));
    let f = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MACH-THREAD");
    assert!(
        f.is_some_and(|f| f.severity == Severity::Costly
            && f.location
                .detail
                .as_deref()
                .is_some_and(|d| d.contains("named by the hole feature"))),
        "{f:?}"
    );
    // A name that is no thread is refused, as a typed thread is.
    let bad = Settings {
        hole_threads: vec![NamedThread {
            face,
            thread: "hello".into(),
        }],
        ..Settings::default()
    };
    assert!(analyze("tapped", &b, &bad).is_err());
}

#[test]
fn a_confirmation_matches_the_thread_however_it_is_spaced() {
    assert_eq!(key("M5 x 0.8"), key("m5x0.8"));
    assert_ne!(key("M5 x 0.8"), key("M5 x 0.5"));
    assert_eq!(key("1/4-20 UNC"), key("1/4-20"));
    assert_ne!(key("1/4-20"), key("1/4-28"));
    let a = rate(
        23.0,
        &Settings {
            tapped: vec!["1/4 - 20".into()],
            ..Settings::default()
        },
    );
    assert!(a.tapped[0].confirmed);
}

#[test]
fn the_clearance_is_the_table_value_for_1_4_20_and_pitches_for_the_rest() {
    let quarter = threads::parse("1/4-20").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(clearance(&quarter, TapKind::Plug), 10.2);
    assert_eq!(clearance(&quarter, TapKind::Bottoming), 5.8);
    // The rule this check had before for every thread without a table value.
    let m6 = threads::parse("M6x1").unwrap_or_else(|e| panic!("{e}"));
    assert!((clearance(&m6, TapKind::Plug) - 5.0).abs() < 1e-9);
    assert!((clearance(&m6, TapKind::Bottoming) - 1.5).abs() < 1e-9);
    let fine = threads::parse("1/4-28").unwrap_or_else(|e| panic!("{e}"));
    assert!((clearance(&fine, TapKind::Plug) - 5.0 * 25.4 / 28.0).abs() < 1e-9);
}

fn engage_findings(a: &crate::Analysis) -> Vec<String> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-THREAD-ENGAGE")
        .map(|f| f.what.clone())
        .collect()
}

/// The thread a hole feature names on the hole of `part(depth)`, in 6061.
fn named(thread: &str, depth: f64) -> crate::Analysis {
    let b = part(depth);
    let face = b
        .faces
        .iter()
        .find(|f| f.kind == "cylinder")
        .map(|f| f.id)
        .unwrap_or_else(|| panic!("no hole wall"));
    let s = Settings {
        material: "aluminum-6061".into(),
        hole_threads: vec![NamedThread {
            face,
            thread: thread.into(),
        }],
        ..Settings::default()
    };
    analyze("tapped", &b, &s).unwrap_or_else(|e| panic!("{e}"))
}

/// Nobody gives the depth of a hole's thread, so MACH-THREAD-ENGAGE compares what the hole
/// allows, not the assumed 2 x D: M3 (needs 6.1 mm in 6061) in a deep blind hole holds.
#[test]
fn a_small_thread_in_a_deep_blind_hole_holds() {
    for thread in ["M3x0.5", "M2x0.4", "#4-40"] {
        let a = named(thread, 28.0);
        assert!(
            engage_findings(&a).is_empty(),
            "{thread}: {:?}",
            engage_findings(&a)
        );
    }
}

/// A blind hole too shallow for the thread: the deepest full thread with a bottoming tap.
#[test]
fn a_shallow_blind_hole_says_what_it_allows() {
    // 9 - 5.8 = 3.2 mm with a bottoming tap; 1/4-20 needs 11.1 mm in 6061.
    let f = engage_findings(&named("1/4-20", 9.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].ends_with("needs about 11.1 mm of thread; the hole allows 3.2 mm"),
        "{f:?}"
    );
}

/// A through hole in a plate too thin for the thread still fails; a thick one holds.
#[test]
fn a_through_hole_in_a_thin_plate_is_too_short() {
    let r = crate::rules::rules().unwrap_or_else(|e| panic!("{e}"));
    let (_, m) = crate::material::lookup("aluminum-6061").unwrap_or_else(|e| panic!("{e}"));
    let group = |depth: f64| Tapped {
        thread: "M6x1".into(),
        from: FROM_FEATURE.into(),
        confirmed: true,
        holes: vec![TapHole {
            faces: vec![3],
            at: [0.0; 3],
            diameter: 5.0,
            depth,
            blind: false,
            thread_depth: (2.0 * 6.0_f64).min(depth),
            plug: None,
            bottoming: None,
        }],
        text: String::new(),
    };
    let engage = |depth: f64| -> Vec<String> {
        check(&r, &[group(depth)], &m)
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .filter(|h| h.finding.rule_id == "MACH-THREAD-ENGAGE")
            .map(|h| h.finding.what)
            .collect()
    };
    let thin = engage(4.0);
    assert_eq!(thin.len(), 1, "{thin:?}");
    assert!(
        thin[0].ends_with("needs about 10.6 mm of thread; the hole allows 4.0 mm"),
        "{thin:?}"
    );
    // A plate as thick as the thread needs, or thicker, holds.
    assert!(engage(10.6).is_empty());
    assert!(engage(20.0).is_empty());
}
