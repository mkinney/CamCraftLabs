//! Tests of the generated rule sets of CamCraftLabs#546: seven controls from
//! `data/ncfacts/` (docs/decisions/546-nclint-fanuc-heidenhain.md), three skipped.
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::{Check, Severity};
use nc_lint::{RuleSet, lint};

/// The controls of the issue that have a set, with their rules and the errors among them
/// (docs/decisions/546-nclint-fanuc-heidenhain.md).
const SETS: [(&str, usize, usize); 7] = [
    ("emco-winnc-sinumerik-operate-tc", 4, 1),
    ("fanuc-16i-18i-ta", 20, 10),
    ("fanuc-21i-ma", 18, 6),
    ("flow-flowcut", 1, 0),
    ("heidenhain-tnc320", 17, 1),
    ("heidenhain-tnc7-basic", 15, 1),
    ("weihong-ncstudio", 11, 4),
];

/// The controls of the issue without a set; the decision file says why.
const SKIPPED: [&str; 3] = [
    "heidenhain-tnc310",
    "heidenhain-tnc406",
    "mazak-integrex-matrix",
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
    let decision = read("docs/decisions/546-nclint-fanuc-heidenhain.md");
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
/// code the rule fires on. "other M-codes" in an object names every M code.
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
                let any_m = code.starts_with('M');
                assert!(
                    sr.claims.iter().any(|cl| &cl.subject == code
                        || cl.object.contains(code.as_str())
                        || (any_m && cl.object.contains("other M-codes"))),
                    "{}: the code {code} of the check is named by no claim",
                    sr.id
                );
            }
        }
    }
}

/// The frame of a Heidenhain ISO program around the given blocks.
fn framed(blocks: &str) -> String {
    format!("%P1 G71 *\n{blocks}\nN99999999 %P1 G71 *\n")
}

fn found(control: &str, text: &str) -> Vec<(usize, String)> {
    lint(text, &generated(control))
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect()
}

/// A sample program of each control: the good lines lint clean, the bad line gives
/// exactly the expected finding.
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str); 5] = [
        (
            "emco-winnc-sinumerik-operate-tc",
            "G54 G90\nG25 S200\nG0 X22 Z2\nG42 G1 X20 F0.2\nG40 G0 X30",
            "G26",
            "EMCO-WINNC-SINUMERIK-OPERATE-TC-04",
        ),
        (
            "fanuc-16i-18i-ta",
            "O1234\nG53 X0.\nG0 X22. Z2.\nG42 G1 X20. F0.2\nW-5.\nG40 G0 U2.\nG70 P10 Q20",
            "G0 X20. U1.",
            "FANUC-16I-18I-TA-02",
        ),
        (
            "fanuc-21i-ma",
            "O1234\nG21\nG90 G54\nG00 X0 Y0 S1000 M03\nG43 H1 Z5.\nG81 Z-5. R1. F100.\nG80 M09",
            "M05 M30",
            "FANUC-21I-MA-01",
        ),
        (
            "flow-flowcut",
            "G20 G90\nG00 X0 Y0\nG41 G01 X1. F10.\nG02 X2. Y1. I0 J1.\nG40",
            "G20 G21",
            "FLOW-FLOWCUT-01",
        ),
        (
            "weihong-ncstudio",
            "G21 G90 G54\nG00 X0 Y0\nG41 D1 G01 X1. F100\nG17\nG02 X3. Y2. R2.\nG40 G01 X5.",
            "G35 X0 Y0 I5. J0 K0",
            "WEIHONG-NCSTUDIO-06",
        ),
    ];
    for (c, good, bad, rule) in samples {
        let line = good.lines().count() + 1;
        let got = found(c, &format!("{good}\n{bad}\n"));
        assert_eq!(got, vec![(line, rule.to_string())], "{c}");
    }
}

/// The two Heidenhain sets read ISO programs. A feed word such as FAUTO is not a number
/// and passes the range; a plain number outside the range does not.
#[test]
fn heidenhain_iso_programs_lint_with_the_expected_findings() {
    let good = "N10 G00 G90 Z+50*\nN20 G200 Q200=+2 Q201=-8 Q206=+60 Q202=+5*\nN30 X+10 Y+10 M99*\nN40 G01 G41 X+20 F200*\nN50 G25 R5*";
    for (c, range) in [
        ("heidenhain-tnc320", "HEIDENHAIN-TNC320-12"),
        ("heidenhain-tnc7-basic", "HEIDENHAIN-TNC7-BASIC-10"),
    ] {
        assert_eq!(found(c, &framed(good)), vec![], "{c}");
        let bad = format!("{good}\nN60 G200 Q206=+100000*");
        assert_eq!(found(c, &framed(&bad)), vec![(7, range.to_string())], "{c}");
    }
}

/// M130 is refused with each form of a cycle call, and is fine alone.
#[test]
fn heidenhain_m130_with_a_cycle_call() {
    for (c, rule) in [
        ("heidenhain-tnc320", "HEIDENHAIN-TNC320-02"),
        ("heidenhain-tnc7-basic", "HEIDENHAIN-TNC7-BASIC-02"),
    ] {
        assert_eq!(
            rule_ids(c, &framed("N10 G01 X+5 M130*")),
            Vec::<String>::new(),
            "{c}"
        );
        for bad in ["X+5 M130 M99", "X+5 M130 M89", "G79 M130"] {
            assert_eq!(rule_ids(c, &framed(&format!("N10 {bad}*"))), [rule], "{c}");
        }
    }
}

/// G40 may stand in a block of its own after an arc on the 21i-MA (p. 240): only the
/// block with the arc itself is refused.
#[test]
fn fanuc_21i_ma_g40_after_an_arc() {
    let c = "fanuc-21i-ma";
    let start = "G41 D1 G01 X1. F100.\nG02 X3. Y2. R2.\n";
    assert_eq!(rule_ids(c, &format!("{start}G40\n")), Vec::<String>::new());
    let bad = format!("{start}G40 G03 X5. Y2. R2.\n");
    assert_eq!(rule_ids(c, &bad), ["FANUC-21I-MA-03"]);
}

/// U and W are a pass depth and a finish allowance in the roughing cycle of the lathe, so
/// X with U is refused only in a G0 or G1 move.
#[test]
fn lathe_cycle_words_are_not_axis_pairs() {
    let c = "fanuc-16i-18i-ta";
    assert_eq!(
        rule_ids(c, "G71 P10 Q20 U0.5 W0.1 F0.3\n"),
        Vec::<String>::new()
    );
    assert_eq!(rule_ids(c, "G1 Z-5. W-1. F0.2\n"), ["FANUC-16I-18I-TA-03"]);
}

/// The axis word of the drilling cycle may be the incremental one.
#[test]
fn lathe_drilling_target_may_be_incremental() {
    let c = "fanuc-16i-18i-ta";
    assert_eq!(rule_ids(c, "G83 W-20. F100\n"), Vec::<String>::new());
    assert_eq!(rule_ids(c, "G87 F100\n"), ["FANUC-16I-18I-TA-09"]);
}
