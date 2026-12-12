//! Tests of the wave 10 generated rule sets (CamCraftLabs#446): seven controls from
//! `data/ncfacts/` (fadal-cnc88 already has its set from CamCraftLabs#363, and two
//! controls are skipped, docs/decisions/446-nclint-wave10.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 10 and the number of rules of each set
/// (docs/decisions/446-nclint-wave10.md).
const WAVE10: [(&str, usize); 7] = [
    ("doosan-puma-lathe", 5),
    ("doosan-puma-mx-tt", 2),
    ("doosan-puma-tt-31i", 1),
    ("dynapath-delta", 3),
    ("emco-winnc-sinumerik-operate-mc", 4),
    ("fanuc-0i-ma", 5),
    ("fanuc-15i-mb", 10),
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
    for (c, _) in WAVE10 {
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
    for (c, n) in WAVE10 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE10 {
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
    for (c, _) in WAVE10 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object. The drift watch then covers every
/// code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE10 {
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
    let samples: [(&str, &str, &str, &str); 7] = [
        (
            "doosan-puma-lathe",
            "G00 X20. Z2.",
            "G41 X10. F500.",
            "DOOSAN-PUMA-LATHE-01",
        ),
        (
            "doosan-puma-mx-tt",
            "G00 X0. Y0.",
            "O9500",
            "DOOSAN-PUMA-MX-TT-02",
        ),
        (
            "doosan-puma-tt-31i",
            "G01 X10. F500.",
            "G68 G00 X0.",
            "DOOSAN-PUMA-TT-31I-01",
        ),
        (
            "dynapath-delta",
            "G01 X10. F100.",
            "G90 G00 X0. Y0.",
            "DYNAPATH-DELTA-01",
        ),
        (
            "emco-winnc-sinumerik-operate-mc",
            "G4 F1",
            "G4",
            "EMCO-WINNC-SINUMERIK-OPERATE-MC-01",
        ),
        (
            "fanuc-0i-ma",
            "G01 X10. F500.",
            "G00 G01 X10. F500.",
            "FANUC-0I-MA-01",
        ),
        (
            "fanuc-15i-mb",
            "G01 X10. Z5.",
            "G00 G01 X10. Z5.",
            "FANUC-15I-MB-01",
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

/// The G33 claim (p. 239) needs Z and K: a block with only one of them is refused,
/// by the rule of the missing word.
#[test]
fn g33_needs_both_the_depth_and_the_pitch() {
    let set = generated("emco-winnc-sinumerik-operate-mc");
    let found = |text: &str| -> Vec<String> {
        let mut ids: Vec<String> = lint(text, &set).into_iter().map(|f| f.rule).collect();
        ids.sort();
        ids
    };
    let (z, k) = (
        "EMCO-WINNC-SINUMERIK-OPERATE-MC-02",
        "EMCO-WINNC-SINUMERIK-OPERATE-MC-04",
    );
    assert_eq!(found("G33 Z-24. K2.\n"), Vec::<String>::new());
    assert_eq!(found("G33 Z-24.\n"), [k]);
    assert_eq!(found("G33 K2.\n"), [z]);
    assert_eq!(found("G33 X30.\n"), [z, k]);
}

/// Rotation G68 and scaling G51 stay active after their block (pp. 516 and 513), and
/// the checks read one block only: no suggested fix may send a forbidden code behind
/// them without the cancel code.
#[test]
fn suggested_fixes_do_not_leave_a_forbidden_code_in_an_active_mode() {
    let set = generated("fanuc-15i-mb");
    for (id, start, cancel) in [
        ("FANUC-15I-MB-07", "G68", "G69"),
        ("FANUC-15I-MB-08", "G68", "G69"),
        ("FANUC-15I-MB-09", "this one", "G50"),
    ] {
        let rule = set.rules.iter().find(|r| r.id == id).unwrap();
        assert!(!rule.advice.suggest.is_empty(), "{id}");
        for s in &rule.advice.suggest {
            assert!(
                s.fix.contains(&format!("before {start}")),
                "{id}: {}",
                s.fix
            );
            assert!(s.fix.contains(cancel), "{id}: {}", s.fix);
            assert!(!s.fix.contains("before or after"), "{id}: {}", s.fix);
        }
    }
    // The two repairs of rule 08, as programs: both lint clean.
    for repaired in ["G54\nG68 X1. Z1. R45.\n", "G68 X1. Z1. R45.\nG69\nG54\n"] {
        assert_eq!(lint(repaired, &set), Vec::new(), "{repaired}");
    }
}
