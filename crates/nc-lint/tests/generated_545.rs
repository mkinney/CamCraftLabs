//! Tests of the generated rule sets of CamCraftLabs#545: six controls from
//! `data/ncfacts/` (docs/decisions/545-nclint-anilam-emco.md), four skipped.
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::{Check, Severity};
use nc_lint::{RuleSet, lint};

/// The controls of the issue that have a set, with their rules and the errors among them
/// (docs/decisions/545-nclint-anilam-emco.md).
const SETS: [(&str, usize, usize); 6] = [
    ("anilam-5300m", 29, 7),
    ("anilam-6000i", 45, 19),
    ("emco-emcotronic-tm02", 11, 6),
    ("emco-f1-cnc", 19, 5),
    ("emco-winnc-emcotronic-mc", 10, 5),
    ("emco-winnc-fanuc31i-tb", 12, 4),
];

/// The controls of the issue without a set; the decision file says why.
const SKIPPED: [&str; 4] = [
    "agie-agievision",
    "anilam-3300m",
    "emco-winnc-fagor8055-mc",
    "emco-winnc-fagor8055-tc",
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

fn rule_ids(control: &str, text: &str) -> Vec<String> {
    let mut ids: Vec<String> = lint(text, &generated(control))
        .into_iter()
        .map(|f| f.rule)
        .collect();
    ids.sort();
    ids
}

#[test]
fn committed_files_are_what_the_generator_writes() {
    for (c, ..) in SETS {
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
    for (c, rules, errors) in SETS {
        let set = generated(c);
        assert_eq!(set.rules.len(), rules, "{c}");
        let n = set
            .rules
            .iter()
            .filter(|r| r.severity == Severity::Error)
            .count();
        assert_eq!(n, errors, "{c}: errors");
    }
}

#[test]
fn every_control_of_the_issue_has_a_set_or_a_reason() {
    let decision = read("docs/decisions/545-nclint-anilam-emco.md");
    for (c, ..) in SETS {
        assert!(nc_lint::builtin::CONTROLS.contains(&c), "{c}");
    }
    for c in SKIPPED {
        assert!(!nc_lint::builtin::CONTROLS.contains(&c), "{c}");
        assert!(decision.contains(&format!("- `{c}`: ")), "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, ..) in SETS {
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
    for (c, ..) in SETS {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object. The drift watch then covers every
/// code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, ..) in SETS {
        for sr in spec(c).rules.iter().filter(|r| r.predicate == "claims") {
            let value = toml::Value::Table(sr.check.clone().unwrap());
            let check: Check = value.try_into().unwrap();
            let codes: Vec<String> = match &check {
                Check::RequiresWord { triggers, .. } | Check::WordsTogether { triggers, .. } => {
                    triggers.clone()
                }
                Check::ForbiddenWhile { codes, .. }
                | Check::OnlyGCode { codes }
                | Check::ProgramEnd { codes, .. } => codes.clone(),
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

/// A sample program of each control: the good lines lint clean, the bad line gives
/// exactly the expected finding. Each program ends with M30.
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str); 6] = [
        (
            "anilam-5300m",
            "G90\nG1 X1. F10.\nG81 Z-0.5 R0.1 F5.\nG80\nG41 X2.\nG1 X3.",
            "G28 Z0.",
            "ANILAM-5300M-01",
        ),
        (
            "anilam-6000i",
            "G120 X4. Y3. Z0. I0. J0. K-1.\nG1 X1. F10.\nG83 Z-0.5 R0.1 I0.1\nG80\nG41 X2.",
            "M0",
            "ANILAM-6000I-02",
        ),
        (
            "emco-emcotronic-tm02",
            "N10 G54 T0101 S1000 M03\nN20 G00 X20. Y0.\nN30 G01 Z-1. F100",
            "N40 G01 X30 Y0.",
            "EMCO-EMCOTRONIC-TM02-06",
        ),
        (
            "emco-f1-cnc",
            "N00 G90\nN01 G00 X1000 Y0 Z200\nN02 G01 X2000 Y0 Z-100 F50",
            "N03 G01 X3000 F900",
            "EMCO-F1-CNC-05",
        ),
        (
            "emco-winnc-emcotronic-mc",
            "N10 G54 T0101 S1000 M3\nN20 G00 X20. Y0.\nN30 G01 Z-1. F100",
            "N40 G92 G59 X10.",
            "EMCO-WINNC-EMCOTRONIC-MC-04",
        ),
        (
            "emco-winnc-fanuc31i-tb",
            "T0101\nG97 S1000 M03\nG00 X22. Z2.\nG42 G01 X20. F0.2",
            "G12.1",
            "EMCO-WINNC-FANUC31I-TB-01",
        ),
    ];
    for (c, good, bad, rule) in samples {
        let program = format!("{good}\n{bad}\nM30\n");
        let line = good.lines().count() + 1;
        let found: Vec<(usize, String)> = lint(&program, &generated(c))
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        assert_eq!(found, vec![(line, rule.to_string())], "{c}");
    }
}

/// The 5300M lets G40 stand alone after an arc (p. 256); the 6000i gives an alarm for it
/// (p. 264), so only the 6000i rule reads the modal arc.
#[test]
fn anilam_g40_after_an_arc() {
    let after = "G41 X1.\nG2 X2. Y1. R1.\nG40\nM30\n";
    assert_eq!(rule_ids("anilam-5300m", after), Vec::<String>::new());
    assert_eq!(rule_ids("anilam-6000i", after), ["ANILAM-6000I-05"]);
    let in_block = "G41 X1.\nG40 G2 X2. Y1. R1.\nM30\n";
    assert_eq!(rule_ids("anilam-5300m", in_block), ["ANILAM-5300M-06"]);
    assert_eq!(rule_ids("anilam-6000i", in_block), ["ANILAM-6000I-05"]);
}

/// G72 alone and G68 alone are legal on the 6000i (G68 alone cancels the rotation, p. 79):
/// no rule asks for a word of them.
#[test]
fn anilam_cancel_forms_are_clean() {
    for text in ["G68\n", "G72\n", "G68 C45.\nG1 X1. F10.\nG68\n"] {
        assert_eq!(rule_ids("anilam-6000i", text), Vec::<String>::new());
    }
}

/// F in the M06 block of the F1 is a switch from 0 to 4 (p. 216), not a feed.
#[test]
fn f1_tool_change_block_is_clean() {
    let text = "N00 M06 D500 S2000 Z0 F0\nN01 M03\nN02 G72 X1000 Y500 Z-100 F50\nN03 M30\n";
    assert_eq!(rule_ids("emco-f1-cnc", text), Vec::<String>::new());
}

/// On the EMCOTRONIC M2 a mirror code is refused while compensation is on and in the block
/// that turns it on (p. 88).
#[test]
fn m2_mirror_needs_g40() {
    let c = "emco-winnc-emcotronic-mc";
    assert_eq!(
        rule_ids(c, "G40\nM91\nG41 G01 X10. F100\n"),
        Vec::<String>::new()
    );
    for bad in ["G41 M91\n", "G42 X10.\nX20. M90\n"] {
        assert_eq!(rule_ids(c, bad), ["EMCO-WINNC-EMCOTRONIC-MC-06"]);
    }
}

/// A missing word of a ManualGuide i cycle is its own warning.
#[test]
fn manual_guide_cycle_words_are_checked_one_by_one() {
    let c = "emco-winnc-fanuc31i-tb";
    let full = "G1040 F100. E50. V80. L2. B1. C2.\n";
    assert_eq!(rule_ids(c, full), Vec::<String>::new());
    assert_eq!(
        rule_ids(c, "G1040 F100. V80. L2. B1.\n"),
        ["EMCO-WINNC-FANUC31I-TB-07", "EMCO-WINNC-FANUC31I-TB-12"]
    );
}
