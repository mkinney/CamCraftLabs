//! The limits of CamCraftLabs#1617 on a block 40 x 40 x 30 with one blind hole. They seed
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

/// Nothing down to 2.5 mm, a note down to 1 mm, costly under it: at each depth and in each material.
#[test]
fn the_size_alone_makes_a_hole_nothing_a_note_or_costly() {
    use Severity::{Costly, Note};
    for (d, want) in [
        (8.0, None),
        (3.0, None),
        (2.6, None),
        (2.5, None),
        (2.4995, None),
        (2.4, Some(Note)),
        (1.0, Some(Note)),
        (0.9995, Some(Note)),
        (0.9, Some(Costly)),
        (0.5, Some(Costly)),
    ] {
        for depth in [2.0, 10.0] {
            for id in ["aluminum-6061", "steel-1018", "stainless-304"] {
                let a = rate(d, depth, &in_material(id));
                let got: Vec<Severity> = small(&a).iter().map(|f| f.severity).collect();
                assert_eq!(got, Vec::from_iter(want), "D{d} x {depth}, {id}");
            }
        }
    }
}

#[test]
fn the_words_say_why_and_name_the_limit() {
    let a = rate(1.0, 2.0, &Settings::default());
    let f = one(&a);
    assert_eq!(f.why.measured.as_deref(), Some("D1.00 mm"));
    assert_eq!(f.why.limit.as_deref(), Some("D2.5 mm or more"));
    assert!(f.why.text.contains("slow and easy to break"), "{f:?}");
    assert!(!f.why.text.contains("costly"), "{}", f.why.text);
    f.validate().unwrap_or_else(|e| panic!("{e:?}"));
    let a = rate(0.9, 2.0, &Settings::default());
    let text = &one(&a).why.text;
    assert!(text.ends_with("Under 1 mm it is costly."), "{text}");
}

#[test]
fn the_limit_is_a_setting_and_follows_a_smaller_tool() {
    let with = |min_drill: f64, tool_min_radius: f64| Settings {
        min_drill,
        tool_min_radius,
        ..Settings::default()
    };
    assert_eq!(limit(&Settings::default()), 2.5);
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
