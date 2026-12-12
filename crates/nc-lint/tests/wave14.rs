//! Tests of the wave 14 generated rule sets (CamCraftLabs#450): three controls from
//! `data/ncfacts/` (yasnac-lx3 already has its set from CamCraftLabs#363, and traub-tx8f
//! is skipped, docs/decisions/450-nclint-wave14.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::builtin::CONTROLS;
use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 14 and the number of rules of each set
/// (docs/decisions/450-nclint-wave14.md).
const WAVE14: [(&str, usize); 3] = [
    ("sinumerik-802d-turn", 8),
    ("syntec-lathe", 3),
    ("syntec-mill", 4),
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

fn ids(text: &str, set: &RuleSet) -> Vec<String> {
    let mut ids: Vec<String> = lint(text, set).into_iter().map(|f| f.rule).collect();
    ids.sort();
    ids
}

#[test]
fn committed_files_are_what_the_generator_writes() {
    for (c, _) in WAVE14 {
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
    for (c, n) in WAVE14 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE14 {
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
    for (c, _) in WAVE14 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object. The drift watch then covers every
/// code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE14 {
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

/// A sample program of each control: the good lines lint clean, the bad line
/// gives exactly the expected finding.
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str); 3] = [
        (
            "sinumerik-802d-turn",
            "N10 G0 X30 Z2",
            "N20 G0 G1 X30 Z-5 F0.2",
            "SINUMERIK-802D-TURN-01",
        ),
        ("syntec-lathe", "G00 X50. Z2.", "M06", "SYNTEC-LATHE-01"),
        (
            "syntec-mill",
            "G00 X0. Y0.",
            "G00 G73 X10. Y10. Z-20. R2. Q3. F200.",
            "SYNTEC-MILL-04",
        ),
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

/// The 802D writes the dwell as G4 (no leading zero); the rule reads it either way.
#[test]
fn the_dwell_is_found_with_or_without_the_leading_zero() {
    let set = generated("sinumerik-802d-turn");
    let rule = "SINUMERIK-802D-TURN-08";
    assert_eq!(ids("N50 G4 F1 G90\n", &set), [rule]);
    assert_eq!(ids("N50 G04 F1 G90\n", &set), [rule]);
    assert_eq!(ids("N50 G4 F1\n", &set), Vec::<String>::new());
}

/// Cutter compensation in a G02/G03 block is refused, and so is a modal arc: the
/// block's motion is then still G02 or G03 (Syntec mill p. 64).
#[test]
fn syntec_mill_compensation_needs_a_straight_move() {
    let set = generated("syntec-mill");
    let rule = "SYNTEC-MILL-02";
    assert_eq!(ids("G02 G41 D1 X20. Y10. R10. F500.\n", &set), [rule]);
    assert_eq!(ids("G02 X20. Y10. R10. F500.\nG40 X30.\n", &set), [rule]);
    assert_eq!(
        ids("G02 X20. Y10. R10. F500.\nG01 G40 X30.\n", &set),
        Vec::<String>::new()
    );
}

/// Lathe arcs written with R lint clean: an incremental W endpoint (the shared engine
/// does not track U/W) and an arc without a written G18 (the lathe starts in G18,
/// p. 34). A full-circle check read both as a full circle; the set has none.
#[test]
fn syntec_lathe_r_arcs_with_w_or_without_g18_are_not_flagged() {
    let set = generated("syntec-lathe");
    let none = Vec::<String>::new();
    assert_eq!(
        ids("G18\nG00 X20. Z0.\nG02 X20. W-10. R10. F0.2\n", &set),
        none
    );
    assert_eq!(
        ids("G18\nG00 X20. Z0.\nG02 X20. Z-10. R10. F0.2\n", &set),
        none
    );
    assert_eq!(
        ids("G00 X20. Y0. Z0.\nG02 X20. Z-10. R10. F0.2\n", &set),
        none
    );
    assert!(
        set.rules
            .iter()
            .all(|r| !matches!(r.check, Check::FullCircleR { .. })),
        "syntec-lathe has a full-circle check, which misreads U/W arcs"
    );
}

/// Every control of the issue is covered: a built-in set, or a skip with its reason in
/// the decision file.
#[test]
fn every_control_of_the_issue_has_a_set_or_a_recorded_skip() {
    let decision = read("docs/decisions/450-nclint-wave14.md");
    for c in [
        "sinumerik-802d-turn",
        "syntec-lathe",
        "syntec-mill",
        "traub-tx8f",
        "yasnac-lx3",
    ] {
        assert!(
            decision.contains(&format!("`{c}`")),
            "{c} not in the decision file"
        );
        let has_set = CONTROLS.contains(&c);
        let skipped = !root().join(format!("rules/generated/{c}.toml")).exists();
        assert!(has_set != skipped, "{c}: a set and a skip, or neither");
    }
}
