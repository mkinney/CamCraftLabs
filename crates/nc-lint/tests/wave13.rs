//! Tests of the wave 13 generated rule sets (CamCraftLabs#449): eight controls from
//! `data/ncfacts/` (num-760t and renishaw-okuma have no facts file and are skipped,
//! docs/decisions/449-nclint-wave13.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 13 and the number of rules of each set
/// (docs/decisions/449-nclint-wave13.md).
const WAVE13: [(&str, usize); 8] = [
    ("num-1060m", 12),
    ("num-1060t", 3),
    ("okuma-osp-u100m", 21),
    ("okuma-osp5020l", 12),
    ("osai-10", 6),
    ("romi-fanuc-0itd-lathe", 9),
    ("sinumerik-801", 2),
    ("sinumerik-802d-mill", 20),
];

/// The two controls of the issue that export no facts (CamCraftLabs#435).
const SKIPPED: [&str; 2] = ["num-760t", "renishaw-okuma"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap()
}

fn facts(control: &str) -> Vec<ncfacts::Fact> {
    ncfacts::load_file(&root().join(format!("data/ncfacts/{control}.jsonl"))).unwrap()
}

fn spec(control: &str) -> Spec {
    Spec::from_toml(&read(&format!("rules/generated/spec/{control}.toml"))).unwrap()
}

fn generated(control: &str) -> RuleSet {
    RuleSet::from_toml(&read(&format!("rules/generated/{control}.toml"))).unwrap()
}

#[test]
fn committed_files_are_what_the_generator_writes() {
    for (c, _) in WAVE13 {
        let text = generate(&spec(c), &facts(c)).unwrap();
        assert_eq!(
            text,
            read(&format!("rules/generated/{c}.toml")),
            "{c}: run `nc-lint gen rules/generated/spec/{c}.toml --out rules/generated/{c}.toml`"
        );
    }
}

#[test]
fn rule_counts_match_the_decision_file() {
    for (c, n) in WAVE13 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

/// The skipped controls have no facts file and no set; if a facts file comes,
/// this test asks for the set.
#[test]
fn skipped_controls_have_no_facts_and_no_set() {
    for c in SKIPPED {
        assert!(
            !root().join(format!("data/ncfacts/{c}.jsonl")).exists(),
            "{c}"
        );
        assert!(
            !root().join(format!("rules/generated/{c}.toml")).exists(),
            "{c}"
        );
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE13 {
        let set = generated(c);
        let sp = spec(c);
        assert_eq!(set.rules.len(), sp.rules.len());
        for (rule, sr) in set.rules.iter().zip(&sp.rules) {
            assert_eq!(rule.id, sr.id);
            assert!(rule.id.starts_with(&c.to_uppercase()), "{}", rule.id);
            assert!(!rule.from_facts.is_empty(), "{} names no fact", rule.id);
            let fired = |text: &str| lint(text, &set).iter().any(|f| f.rule == rule.id);
            assert!(!fired(&sr.clean), "{} fires on its clean program", rule.id);
            assert!(fired(&sr.fault), "{} does not fire on its fault", rule.id);
        }
    }
}

#[test]
fn committed_rules_have_no_drift() {
    for (c, _) in WAVE13 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object. The drift watch then covers every
/// code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE13 {
        for sr in spec(c).rules {
            if sr.predicate != "claims" {
                continue;
            }
            let value = toml::Value::Table(sr.check.clone().unwrap());
            let check: Check = value.try_into().unwrap();
            let codes: Vec<String> = match &check {
                Check::RequiresWord { triggers, .. } => triggers.clone(),
                Check::WordsTogether { triggers, .. } => triggers.clone(),
                Check::ForbiddenWhile { codes, .. } | Check::OnlyGCode { codes } => codes.clone(),
                Check::SameGroup { groups } => groups.concat(),
                _ => continue,
            };
            for code in &codes {
                assert!(
                    sr.claims
                        .iter()
                        .any(|cl| &cl.subject == code || cl.object.contains(code.as_str())),
                    "{}: the code {code} of the check is named by no claim",
                    sr.id
                );
            }
        }
    }
}

/// A sample program of each control: the good line lints clean, the bad line
/// gives exactly the expected finding. The sets of the 802D mill and the
/// OSP-U100M have a program end rule, so the last line of their sample ends
/// the program (802D) or is the missing end itself (U100M).
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str); 8] = [
        (
            "num-1060m",
            "G01 X10. Y10. F500",
            "G00 G01 X10. F500",
            "NUM-1060M-11",
        ),
        (
            "num-1060t",
            "G01 X10. Z-5. F0.2",
            "G96 G97 S200",
            "NUM-1060T-01",
        ),
        (
            "okuma-osp-u100m",
            "N10 G15 H1",
            "N90 M05",
            "OKUMA-OSP-U100M-21",
        ),
        (
            "okuma-osp5020l",
            "N10 G97 S600 M03",
            "N20 G200 X100",
            "OKUMA-OSP5020L-02",
        ),
        ("osai-10", "G01 X10 F500", "G00 G01 X10 F500", "OSAI-10-01"),
        (
            "romi-fanuc-0itd-lathe",
            "G00 X50. Z2.",
            "G70 Q200",
            "ROMI-FANUC-0ITD-LATHE-02",
        ),
        (
            "sinumerik-801",
            "G26 S2000",
            "G0 G26 S2000",
            "SINUMERIK-801-01",
        ),
        (
            "sinumerik-802d-mill",
            "G1 X10. Y5. F300",
            "G0 G1 Z50 M30",
            "SINUMERIK-802D-MILL-06",
        ),
    ];
    for (c, good, bad, rule) in samples {
        let set = generated(c);
        let program = format!("{good}\n{bad}\n");
        let found: Vec<(usize, String)> = lint(&program, &set)
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        assert_eq!(found, vec![(2, rule.to_string())], "{c}");
    }
}
