//! MACH-THREAD-ENGAGE (CamCraftLabs#635): a tapped thread long enough to hold in its material.
//! The examples of the issue on the clean block, and the class of each material.

mod common;

use common::data;
use findings::Severity;
use machinability::engage::{Engage, Length};
use machinability::settings::{ThreadSpec, parse_thread};
use machinability::threads::{Place, check_at};
use machinability::{Settings, analyze_file, material, rules};

fn rate(material: &str, thread: &str) -> machinability::Analysis {
    let s = Settings {
        material: material.into(),
        threads: vec![parse_thread(thread).expect("thread")],
        ..Settings::default()
    };
    analyze_file(&data("parts/clean.brep.json"), &s).expect("analyze")
}

fn of<'a>(a: &'a machinability::Analysis, rule: &str) -> Vec<&'a findings::Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .inspect(|f| f.validate().expect("complete finding"))
        .collect()
}

#[test]
fn m6_four_mm_deep_in_6061_is_too_short() {
    let a = rate("aluminum-6061", "M6x1:4");
    let f = of(&a, "MACH-THREAD-ENGAGE");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(
        f[0].what
            .contains("M6x1 in Aluminium 6061-T6 needs about 10.6 mm of thread; 4.0 mm is given"),
        "{}",
        f[0].what
    );
    assert_eq!(f[0].why.measured.as_deref(), Some("4.0 mm of thread"));
    assert_eq!(
        f[0].why.limit.as_deref(),
        Some("10.6 mm (1.5 x D + 1.6 mm in a light alloy)")
    );
    assert!(f[0].why.text.contains("if the screw carries load"), "{f:?}");
    assert!(
        f[0].why
            .source
            .document
            .as_deref()
            .is_some_and(|d| d.contains("Walsh") && d.contains("p. 9.1")),
        "{f:?}"
    );
    assert!(
        a.deductions
            .iter()
            .any(|d| d.rule_id == "MACH-THREAD-ENGAGE")
    );
    assert!(a.checks.iter().any(|c| c == "thread too short to hold"));
}

/// A larger screw needs a longer thread in this rule (M8 needs more than M6), so a
/// bigger diameter alone never clears the finding: no suggestion may offer it.
#[test]
fn no_suggestion_offers_a_larger_screw_alone() {
    let a = rate("aluminum-6061", "M6x1:4");
    let f = of(&a, "MACH-THREAD-ENGAGE");
    assert_eq!(f.len(), 1, "{f:?}");
    let fixes: Vec<&str> = f[0].suggestions.iter().map(|s| s.fix.as_str()).collect();
    assert_eq!(fixes.len(), 3, "{fixes:?}");
    for fix in &fixes {
        let lower = fix.to_lowercase();
        assert!(
            !lower.contains("larger screw") && !lower.contains("bigger screw"),
            "{fix}"
        );
    }
    assert!(
        fixes.iter().any(|x| x.contains("through hole with a nut")),
        "{fixes:?}"
    );
    let m8_part = rate("aluminum-6061", "M8x1.25:10.6");
    let m8 = of(&m8_part, "MACH-THREAD-ENGAGE");
    assert_eq!(
        m8.len(),
        1,
        "a larger screw at the same depth still fails: {m8:?}"
    );
}

#[test]
fn m6_twelve_mm_deep_in_6061_holds() {
    assert!(of(&rate("aluminum-6061", "M6x1:12"), "MACH-THREAD-ENGAGE").is_empty());
}

#[test]
fn m6_nine_mm_deep_in_mild_steel_is_just_enough() {
    assert!(of(&rate("steel-1018", "M6x1:9"), "MACH-THREAD-ENGAGE").is_empty());
    let short = rate("steel-1018", "M6x1:8.9");
    let f = of(&short, "MACH-THREAD-ENGAGE");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].what.contains("needs about 9.0 mm"), "{}", f[0].what);
}

/// A thread deeper than it needs is MACH-THREAD's deep-thread finding, not a second one here.
#[test]
fn m6_25_mm_deep_is_the_deep_thread_finding_only() {
    let a = rate("aluminum-6061", "M6x1:25");
    assert!(of(&a, "MACH-THREAD-ENGAGE").is_empty());
    assert!(
        of(&a, "MACH-THREAD")
            .iter()
            .any(|f| f.what.contains("x its diameter")),
        "{:?}",
        a.report.findings
    );
}

#[test]
fn plastics_wood_and_pipe_threads_are_not_checked() {
    for m in ["acetal", "plywood", "g10-fr4"] {
        assert!(
            of(&rate(m, "M6x1:3"), "MACH-THREAD-ENGAGE").is_empty(),
            "{m}"
        );
    }
    assert!(of(&rate("aluminum-6061", "1/8-27 NPT:4"), "MACH-THREAD-ENGAGE").is_empty());
}

#[test]
fn no_thread_no_check() {
    let a = analyze_file(&data("parts/clean.brep.json"), &Settings::default()).expect("analyze");
    assert!(!a.checks.iter().any(|c| c == "thread too short to hold"));
}

/// Every metal has a class; plastics, wood and composites have none.
#[test]
fn each_metal_has_an_engagement_class() {
    let t = material::table().expect("materials");
    for (id, m) in &t.materials {
        let metal = ["N", "P", "M", "K", "S"].contains(&m.group.as_str());
        assert_eq!(m.thread_engage.is_some(), metal, "{id}");
    }
    let class = |id: &str| t.materials[id].thread_engage;
    assert_eq!(class("aluminum-7075"), Some(Engage::Light));
    assert_eq!(class("brass-c360"), Some(Engage::Light));
    assert_eq!(class("cast-iron-gray"), Some(Engage::Steel));
    assert_eq!(class("titanium-6al4v"), Some(Engage::Steel));
    assert_eq!(Engage::Hard.needed(6.0), 6.0);
    assert_eq!(Engage::Steel.needed(6.0), 9.0);
    assert!((Engage::Light.needed(6.0) - 10.6).abs() < 1e-9);
}

/// A thread of a hole (a confirmed tap drill or a hole feature) marks the hole's faces.
#[test]
fn a_hole_thread_marks_its_faces() {
    let r = rules::rules().expect("rules");
    let (_, m) = material::lookup("aluminum-6061").expect("material");
    let spec = ThreadSpec {
        spec: "M6x1".into(),
        depth: 6.0,
        hole_depth: Some(10.0),
    };
    let faces = [4, 5];
    let place = Place {
        at: [1.0, 2.0, 3.0],
        faces: &faces,
        from: "named by the hole feature",
        could_go_through: false,
    };
    let hits = check_at(&r, &spec, Length::Allowed(6.0), &m, place).expect("check");
    let h = hits
        .iter()
        .find(|h| h.finding.rule_id == "MACH-THREAD-ENGAGE")
        .expect("finding");
    assert_eq!(h.faces, vec![4, 5]);
    assert!(
        h.finding
            .what
            .ends_with("needs about 10.6 mm of thread; the hole allows 6.0 mm"),
        "{}",
        h.finding.what
    );
    assert_eq!(
        h.finding.why.measured.as_deref(),
        Some("6.0 mm of thread the hole allows")
    );
    assert_eq!(h.at, [1.0, 2.0, 3.0]);
    assert_eq!(
        h.finding.location.detail.as_deref(),
        Some("thread M6x1 (named by the hole feature)")
    );
}
