//! Tests of the wave 3 generated rule sets (CamCraftLabs#438): eight controls from
//! `data/ncfacts/` (two more are skipped, docs/decisions/438-nclint-wave3.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 3 and the number of rules of each set
/// (docs/decisions/438-nclint-wave3.md).
const WAVE3: [(&str, usize); 8] = [
    ("fagor-8055t", 11),
    ("fagor-8065", 8),
    ("fagor-8070", 9),
    ("fanuc-0id", 14),
    ("fanuc-0if-lathe", 7),
    ("fanuc-15b-mc", 14),
    ("fanuc-30i-lathe", 5),
    ("fanuc-30i-mc", 12),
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
    for (c, _) in WAVE3 {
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
    for (c, n) in WAVE3 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE3 {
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
    for (c, _) in WAVE3 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object. The drift watch then covers every
/// code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE3 {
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
    let samples: [(&str, &str, &str, &str); 8] = [
        ("fagor-8055t", "G159 N1", "G159", "FAGOR-8055T-10"),
        (
            "fagor-8065",
            "G09 X1. Y1. I0.5",
            "G31 X1. Y1.",
            "FAGOR-8065-10",
        ),
        ("fagor-8070", "G30 Z0.", "G10 G11 X1.", "FAGOR-8070-02"),
        ("fanuc-0id", "G05.1 Q1", "G65 A1.", "FANUC-0ID-06"),
        ("fanuc-0if-lathe", "G36 X50.", "G37", "FANUC-0IF-LATHE-04"),
        ("fanuc-15b-mc", "G04 P500", "G54.2", "FANUC-15B-MC-07"),
        ("fanuc-30i-lathe", "G36 X50.", "G37", "FANUC-30I-LATHE-04"),
        ("fanuc-30i-mc", "G54.2 P1", "G05.1", "FANUC-30I-MC-07"),
    ];
    for (c, good, bad, rule) in samples {
        let set = generated(c);
        let program = format!("{good}\n{bad}\n");
        let line = good.lines().count() + 1;
        let found: Vec<(usize, String)> = lint(&program, &set)
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        assert_eq!(found, vec![(line, rule.to_string())], "{c}");
    }
}

/// Good programs that earlier drafts of these sets flagged (PR review): a bare G04
/// is a block preparation stop on the 8055 T, M and H are parameters of the Fagor
/// turning cycles (8055 T and 8065; the 8070 facts hold no cycle words, so its set does
/// not judge them), and a repeat of the active plane is no plane change.
#[test]
fn valid_programs_have_no_findings_in_both_engines() {
    const TURNING: &str = "G81 X0 Z0 Q10 R20 C1 L0.5 M0.5 F0.2 H0.1\n\
        G66 X0 Z0 I1 C1 A1 L0.5 M-0.5 H0.1 S10 E20\n";
    let mut cases = vec![
        ("fagor-8055t", "G04\nG4\nG04 K\nG04 K50\n".to_string()),
        ("fagor-8055t", TURNING.to_string()),
        ("fagor-8065", TURNING.to_string()),
        ("fagor-8070", TURNING.to_string()),
    ];
    for plane in ["G17", "G18", "G19"] {
        for control in ["fanuc-15b-mc", "fanuc-30i-mc"] {
            let text = format!("{plane}\nG01 X10. Z10. F100.\nG41 D1 X20.\n{plane} X25.\n");
            cases.push((control, text));
        }
    }
    let mut found = Vec::new();
    for (control, text) in cases {
        for f in lint(&text, &generated(control)) {
            found.push(format!("{} on `{}`", f.rule, f.block));
        }
        let set = camcraft_nclint::RuleSet::builtin(control).unwrap();
        for f in camcraft_nclint::lint(&text, &set) {
            found.push(format!("fold-in {} on `{}`", f.rule, f.block));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// One fault gives one finding: no pair of codes is in two same-group rules of a set.
#[test]
fn fagor_8070_same_group_rules_do_not_overlap() {
    let set = generated("fagor-8070");
    for (block, rule) in [
        ("G40 G41", "FAGOR-8070-03"),
        ("G136 G137", "FAGOR-8070-03"),
        ("G138 G139", "FAGOR-8070-03"),
        ("G33 G63", "FAGOR-8070-01"),
        ("G96 G97", "FAGOR-8070-11"),
    ] {
        let found: Vec<String> = lint(block, &set).into_iter().map(|f| f.rule).collect();
        assert_eq!(found, [rule], "{block}");
    }
}

/// A removed claim makes the generator refuse the rule, and a changed claim
/// is drift that names the rule.
#[test]
fn a_removed_or_changed_claim_is_refused_or_drifts() {
    let c = "fagor-8065";
    let all = facts(c);
    let is_it = |f: &ncfacts::Fact| f.subject == "G30" && f.predicate == "same_block";
    let gone: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let err = generate(&spec(c), &gone).unwrap_err();
    assert!(err.contains("FAGOR-8065-04"), "{err}");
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
    assert!(msgs.iter().any(|m| m.contains("FAGOR-8065-04")), "{msgs:?}");
}
