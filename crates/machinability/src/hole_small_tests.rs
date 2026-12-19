//! The examples of CamCraftLabs#637 on a block 40 x 40 x 30 with one blind hole. They seed
//! MACH-HOLE-SMALL (its `seeded_by`), which no part of expected.json fires.

use super::*;
use crate::analysis::{Analysis, analyze};
use crate::tests::block_with_hole;
use findings::Finding;

fn rate(d: f64, depth: f64, s: &Settings) -> Analysis {
    analyze("small", &block_with_hole(d, depth), s).unwrap_or_else(|e| panic!("{e}"))
}

fn small(a: &Analysis) -> Vec<&Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == RULE)
        .collect()
}

fn in_material(id: &str) -> Settings {
    Settings {
        material: id.into(),
        ..Settings::default()
    }
}

/// The one finding of the rule.
fn one(a: &Analysis) -> &Finding {
    let f = small(a);
    assert_eq!(f.len(), 1, "{f:?}");
    f[0]
}

#[test]
fn a_small_shallow_hole_in_aluminium_is_a_note() {
    let a = rate(1.0, 2.0, &Settings::default());
    let f = one(&a);
    assert_eq!(f.severity, Severity::Note);
    assert_eq!(f.why.measured.as_deref(), Some("D1.00 mm"));
    assert_eq!(f.why.limit.as_deref(), Some("D3 mm or more"));
    assert!(!f.why.text.contains("costly here"), "{}", f.why.text);
    f.validate().unwrap_or_else(|e| panic!("{e:?}"));
}

#[test]
fn a_small_deep_hole_in_stainless_is_costly_and_names_both_reasons() {
    let a = rate(1.0, 8.0, &in_material("stainless-304"));
    let f = one(&a);
    assert_eq!(f.severity, Severity::Costly);
    assert!(
        f.why.text.contains("deeper than 3 x its diameter and")
            && f.why.text.contains("work-hardens or is tough"),
        "{}",
        f.why.text
    );
}

#[test]
fn depth_alone_or_a_tough_material_alone_makes_it_costly() {
    let deep = rate(1.0, 8.0, &Settings::default());
    assert_eq!(one(&deep).severity, Severity::Costly);
    assert!(!one(&deep).why.text.contains("tough"));
    for id in ["stainless-304", "titanium-6al4v"] {
        let a = rate(1.0, 2.0, &in_material(id));
        assert_eq!(one(&a).severity, Severity::Costly, "{id}");
        assert!(!one(&a).why.text.contains("is deeper than"), "{id}");
    }
    // Carbon steel is not in the tough group.
    let steel = rate(1.0, 2.0, &in_material("steel-1018"));
    assert_eq!(one(&steel).severity, Severity::Note);
}

#[test]
fn a_hole_of_the_limit_or_more_gives_nothing() {
    for d in [3.0, 2.9995, 3.3, 8.0] {
        for id in ["aluminum-6061", "stainless-304"] {
            let a = rate(d, 8.0, &in_material(id));
            assert!(small(&a).is_empty(), "D{d} {id}");
        }
    }
    assert_eq!(small(&rate(2.9, 8.0, &Settings::default())).len(), 1);
}

#[test]
fn the_limit_is_a_setting_and_follows_a_smaller_tool() {
    let with = |min_drill: f64, tool_min_radius: f64| Settings {
        min_drill,
        tool_min_radius,
        ..Settings::default()
    };
    assert_eq!(limit(&Settings::default()), 3.0);
    // A mold shop with a 1 mm end mill: a D1 hole is normal there, a D0.8 hole is not.
    let mold = with(3.0, 0.5);
    assert_eq!(limit(&mold), 1.0);
    assert!(small(&rate(1.0, 2.0, &mold)).is_empty());
    assert_eq!(small(&rate(0.8, 2.0, &mold)).len(), 1);
    // A larger smallest tool does not raise the limit.
    assert_eq!(limit(&with(3.0, 6.0)), 3.0);
    assert!(small(&rate(2.5, 2.0, &with(2.0, 3.0))).is_empty());
    // 0 turns the rule off.
    assert!(small(&rate(1.0, 8.0, &with(0.0, 3.0))).is_empty());
}

#[test]
fn the_mcp_tool_takes_the_limit() {
    let read = |v: serde_json::Value| crate::mcp::settings_from(&v);
    let s = read(serde_json::json!({"min_drill": 2})).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.min_drill, 2.0);
    assert!(s.workholding_height.is_none() && s.tool_length.is_none());
    for bad in [serde_json::json!(-1), serde_json::json!("two")] {
        let e = read(serde_json::json!({ "min_drill": bad }));
        assert!(e.is_err_and(|e| e.starts_with("min_drill")));
    }
}

#[test]
fn settings_saved_before_the_rule_read_with_the_default() {
    let mut v = serde_json::to_value(Settings::default()).unwrap_or_else(|e| panic!("{e}"));
    if let Some(o) = v.as_object_mut() {
        assert!(o.remove("min_drill").is_some());
    }
    let s: Settings = serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.min_drill, crate::settings::DEFAULT_MIN_DRILL);
}
