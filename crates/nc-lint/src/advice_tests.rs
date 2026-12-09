//! Each shipped rule has a seeded case whose rendered finding has every field.

use super::*;
use crate::{RuleSet, lint};
use std::collections::BTreeSet;

const FANUC: &str = include_str!("../../../rules/generated/fanuc-0if-mc.toml");
const HAAS: &str = include_str!("../../../rules/generated/haas-ngc-mill.toml");

const FANUC_SEED: &str = "O12345\nG00 X10 Y0.\nG01 X5.\nF0.\nG02 X0. Y5.\nG83 X1. Y1. Z-5. R1. F10.\n\
                G28 Z0.\nG80\nG41 D1 G01 X1. F10.\nG18\nG40\nG02 X2. Y2. I1. J0.\nG40 X3.\nG01 X\n";
const HAAS_SEED: &str = "G00 X1 Y0. Z0.\nM3 M8 S100\nG00 G01 X2.\nG01 X3.\nG43 H0\nG41 X1.\n\
                G02 X4. Y0. R1. I1.\nG03 X4. Y0. R2.\nG81 X1. Y1. R1. F5.\nG80\nM06\n";

fn shared(rules: &str, program: &str) -> (RuleSet, Vec<findings::Finding>) {
    let set = RuleSet::from_toml(rules).unwrap();
    let list = lint(program, &set)
        .iter()
        .map(|f| f.to_shared("seed.nc"))
        .collect();
    (set, list)
}

#[test]
fn every_shipped_rule_has_complete_guidance() {
    for text in [FANUC, HAAS] {
        let set = RuleSet::from_toml(text).unwrap();
        for r in &set.rules {
            assert!(r.advice.is_complete(), "{} has no complete guidance", r.id);
        }
    }
}

#[test]
fn every_rule_seeded_case_renders_all_fields() {
    for (rules, program) in [(FANUC, FANUC_SEED), (HAAS, HAAS_SEED)] {
        let (set, list) = shared(rules, program);
        let seen: BTreeSet<&str> = list.iter().map(|f| f.rule_id.as_str()).collect();
        for r in &set.rules {
            assert!(seen.contains(r.id.as_str()), "{} did not fire", r.id);
        }
        for f in &list {
            f.validate().unwrap();
            let t = findings::render_text(f);
            let m = findings::render_markdown(std::slice::from_ref(f));
            let rule = set.rules.iter().find(|r| r.id == f.rule_id).unwrap();
            let why = rule.advice.why.as_deref().unwrap();
            for out in [&t, &m] {
                assert!(out.contains(&f.rule_id), "{out}");
                assert!(out.contains(why), "{out}");
                assert!(out.contains(&format!("{} p.{}", rule.source.doc, rule.source.page)));
                assert!(out.contains(f.severity.label()), "{out}");
            }
            let line = f.location.line.unwrap();
            assert!(t.contains(&format!("seed.nc:{line}")), "{t}");
            assert!(m.contains(&format!("line {line}")), "{m}");
            assert!(t.contains(f.location.block.as_deref().unwrap()), "{t}");
            for s in &f.suggestions {
                assert!(t.contains(&s.fix) && t.contains(&s.trade_off), "{t}");
            }
            if let Some(n) = &f.no_safe_suggestion {
                assert!(t.contains(n) && m.contains(n));
            }
        }
    }
}

#[test]
fn rules_without_a_fix_say_why() {
    let (_, list) = shared(HAAS, HAAS_SEED);
    let f = list
        .iter()
        .find(|f| f.rule_id == "HAAS-NGC-MILL-10")
        .unwrap();
    assert!(f.suggestions.is_empty());
    assert!(f.no_safe_suggestion.is_some());
}

#[test]
fn unsure_fixes_are_marked() {
    let (_, list) = shared(HAAS, HAAS_SEED);
    let f = list
        .iter()
        .find(|f| f.rule_id == "HAAS-NGC-MILL-05")
        .unwrap();
    assert!(
        f.suggestions
            .iter()
            .all(|s| s.confidence == Confidence::Unsure)
    );
    assert!(findings::render_text(f).contains("not sure"));
}

#[test]
fn measured_value_and_limit_are_filled_for_numeric_checks() {
    let (_, list) = shared(FANUC, FANUC_SEED);
    let f = list
        .iter()
        .find(|f| f.rule_id == "FANUC-0IF-MC-02")
        .unwrap();
    assert_eq!(f.why.measured.as_deref(), Some("O12345"));
    assert_eq!(f.why.limit.as_deref(), Some("1..9999"));
    assert_eq!(f.location.line, Some(1));
}

#[test]
fn a_rule_without_guidance_still_gives_a_valid_finding_that_says_so() {
    let text = "control = \"t\"\ntitle = \"T\"\n[[rule]]\nid = \"T-1\"\nkind = \"requires_word\"\n\
                triggers = [\"G01\"]\nany_of = [\"F\"]\nscope = \"modal\"\nfact = \"G01 needs F.\"\n\
                source = { doc = \"D\", page = 2 }\n";
    let set = RuleSet::from_toml(text).unwrap();
    assert!(!set.rules[0].advice.is_complete());
    let f = &lint("G01 X1.\n", &set)[0].to_shared("a.nc");
    f.validate().unwrap();
    assert_eq!(f.why.text, "G01 needs F.");
    assert!(
        f.no_safe_suggestion
            .as_deref()
            .unwrap()
            .contains("no guidance")
    );
}

#[test]
fn a_misspelt_guidance_key_is_an_error() {
    let text = "control = \"t\"\ntitle = \"T\"\n[[rule]]\nid = \"T-1\"\nkind = \"word_format\"\n\
                fact = \"x\"\nsource = { doc = \"D\", page = 2 }\nwhy_it = \"x\"\n";
    assert!(RuleSet::from_toml(text).is_err());
    let bad = "control = \"t\"\ntitle = \"T\"\n[[rule]]\nid = \"T-1\"\nkind = \"word_format\"\n\
               fact = \"x\"\nsource = { doc = \"D\", page = 2 }\nimpact = \"awful\"\n";
    assert!(RuleSet::from_toml(bad).is_err());
}
