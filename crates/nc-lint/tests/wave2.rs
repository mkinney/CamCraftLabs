//! Tests of the wave 2 generated rule sets (CamCraftLabs#437): ten controls from
//! `data/ncfacts/`. The committed files match the generator, each rule fires on
//! its faulty program and not on its clean one, no claim has drifted, and a
//! sample program of each control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 2 and the number of rules of each set
/// (docs/decisions/437-nclint-wave2.md).
const WAVE2: [(&str, usize); 10] = [
    ("cincinnati-hawk-fanuc", 4),
    ("cnc46208-lathe", 10),
    ("emco-winnc-fanuc0-mc", 10),
    ("emco-winnc-fanuc0-tc", 9),
    ("emco-winnc-fanuc21-mb", 9),
    ("emco-winnc-fanuc21-tb", 9),
    ("fagor-8035t", 12),
    ("fagor-8037m", 12),
    ("fagor-8037t", 12),
    ("fagor-8055m", 13),
];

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
    for (c, _) in WAVE2 {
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
    for (c, n) in WAVE2 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE2 {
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
    for (c, _) in WAVE2 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object (a `cutter-comp` claim that lists
/// G17, G18, G19). The drift watch then covers every code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE2 {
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
/// gives exactly the expected finding.
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str); 10] = [
        (
            "cincinnati-hawk-fanuc",
            "T0101 M76",
            "M03 M08 S1000",
            "CINCINNATI-HAWK-FANUC-02",
        ),
        (
            "cnc46208-lathe",
            "G70 P100 Q200",
            "G70 P100",
            "CNC46208-LATHE-08",
        ),
        (
            "emco-winnc-fanuc0-mc",
            "G41 H1 G01 X1. F100.",
            "G41 G01 X1. F100.",
            "EMCO-WINNC-FANUC0-MC-02",
        ),
        (
            "emco-winnc-fanuc0-tc",
            "G04 U1.",
            "G04",
            "EMCO-WINNC-FANUC0-TC-04",
        ),
        (
            "emco-winnc-fanuc21-mb",
            "M98 P1000",
            "M98",
            "EMCO-WINNC-FANUC21-MB-07",
        ),
        (
            "emco-winnc-fanuc21-tb",
            "G7.1 C20.",
            "G7.1",
            "EMCO-WINNC-FANUC21-TB-09",
        ),
        ("fagor-8035t", "G33 Z-20 L1.5", "G33 Z-20", "FAGOR-8035T-08"),
        ("fagor-8037m", "G54", "G90 G54", "FAGOR-8037M-05"),
        ("fagor-8037t", "G159 N2", "G159", "FAGOR-8037T-10"),
        (
            "fagor-8055m",
            "G01 X10 F100",
            "G00 G01 X10 F100",
            "FAGOR-8055M-01",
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

/// A removed claim makes the generator refuse the rule, and a changed claim
/// is drift that names the rule.
#[test]
fn a_removed_or_changed_claim_is_refused_or_drifts() {
    let c = "fagor-8055m";
    let all = facts(c);
    let is_it = |f: &ncfacts::Fact| f.subject == "G41" && f.predicate == "conflicts_with";
    let gone: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let err = generate(&spec(c), &gone).unwrap_err();
    assert!(err.contains("FAGOR-8055M-03"), "{err}");
    let changed: Vec<_> = all
        .iter()
        .cloned()
        .map(|mut f| {
            if is_it(&f) {
                f.object = "something else".into();
            }
            f
        })
        .collect();
    let msgs = drift(&generated(c), &changed);
    assert!(
        msgs.iter().any(|m| m.contains("FAGOR-8055M-03")),
        "{msgs:?}"
    );
}
