//! Tests of the wave 6 generated rule sets (CamCraftLabs#441): eight controls from
//! `data/ncfacts/` (two more are skipped, docs/decisions/441-nclint-wave6.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 6 and the number of rules of each set
/// (docs/decisions/441-nclint-wave6.md).
const WAVE6: [(&str, usize); 8] = [
    ("mitsubishi-m800", 15),
    ("mitsubishi-m800-lathe", 8),
    ("miyano-fanuc-lathe", 18),
    ("okuma-osp-7000l", 11),
    ("okuma-osp-e100l", 19),
    ("okuma-osp-e100m", 17),
    ("okuma-osp-p200l", 17),
    ("okuma-osp-p200m", 17),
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
    for (c, _) in WAVE6 {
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
    for (c, n) in WAVE6 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE6 {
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
    for (c, _) in WAVE6 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object (a nose radius compensation claim
/// that lists G17/G18/G19 and G31). The drift watch then covers every code the
/// rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE6 {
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
    let samples: [(&str, &str, &str, &str); 8] = [
        (
            "mitsubishi-m800",
            "G90 G54 G00 X0. Y0.",
            "G90 G68.2 X0. Y0. Z0. I0. J30. K0.",
            "MITSUBISHI-M800-02",
        ),
        (
            "mitsubishi-m800-lathe",
            "G00 X20. Z2.",
            "G00 G83 Z-10. Q2000 F0.1",
            "MITSUBISHI-M800-LATHE-05",
        ),
        (
            "miyano-fanuc-lathe",
            "G04 P2500",
            "G04 P2.5",
            "MIYANO-FANUC-LATHE-18",
        ),
        (
            "okuma-osp-7000l",
            "G04 F1.",
            "G04 P1000",
            "OKUMA-OSP-7000L-01",
        ),
        (
            "okuma-osp-e100l",
            "G96 S150 M03",
            "G96 M03",
            "OKUMA-OSP-E100L-03",
        ),
        ("okuma-osp-e100m", "M03", "M03 M08", "OKUMA-OSP-E100M-02"),
        (
            "okuma-osp-p200l",
            "G97 S800 M03",
            "G97 M03",
            "OKUMA-OSP-P200L-03",
        ),
        ("okuma-osp-p200m", "G15 H1", "G15", "OKUMA-OSP-P200M-10"),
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

/// The findings of a program as (line, rule), the same from both engines.
fn findings(control: &str, program: &str) -> Vec<(usize, String)> {
    let found: Vec<(usize, String)> = lint(program, &generated(control))
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect();
    let foldin = camcraft_nclint::RuleSet::builtin(control).unwrap();
    let other: Vec<(usize, String)> = camcraft_nclint::lint(program, &foldin)
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect();
    assert_eq!(found, other, "{control}\n{program}");
    found
}

/// A `$` line continues the block before it on the Okuma lathes: a word on it
/// counts for that block, and a word that both lines lack is still a finding.
#[test]
fn a_continued_block_of_an_okuma_lathe_is_one_block() {
    for (c, program) in [
        ("okuma-osp-7000l", "G85 N100\n$ D2. F0.3 U0.4 W0.2\n"),
        ("okuma-osp-7000l", "G04\n$ F1.\n"),
        ("okuma-osp-e100l", "G96 M03\n$ S150\n"),
        ("okuma-osp-e100l", "G88 N100 D0.3 B60.\n$ H0.9 F1.5\n"),
        ("okuma-osp-p200l", "G96 M03\n$ S150\n"),
    ] {
        assert_eq!(findings(c, program), [], "{c}\n{program}");
    }
    for (c, program, rule) in [
        (
            "okuma-osp-7000l",
            "G85 N100\n$ F0.3\n",
            "OKUMA-OSP-7000L-09",
        ),
        ("okuma-osp-e100l", "G96\n$ M03\n", "OKUMA-OSP-E100L-03"),
        ("okuma-osp-p200l", "G96\n$ M03\n", "OKUMA-OSP-P200L-03"),
    ] {
        assert_eq!(findings(c, program), [(1, rule.to_string())], "{c}");
    }
}

/// Good programs that a dropped rule refused: the R form of G178/G179 on the
/// face (X is the hole position) and on the side (Z is), and an arc with a
/// `,R` corner.
#[test]
fn good_programs_of_the_dropped_rules_lint_clean() {
    for (c, program) in [
        ("okuma-osp-p200l", "G94 G178 X60. C0 R-20. K5. F100.\n"),
        ("okuma-osp-p200l", "G94 G178 Z-30. C0 R-20. I5. F100.\n"),
        ("okuma-osp-p200l", "G94 G179 X60. C0 R-20. K5. F100.\n"),
        ("okuma-osp-p200l", "G94 G179 Z-30. C0 R-20. I5. F100.\n"),
        (
            "mitsubishi-m800",
            "G17 G01 X0. Y0. F300.\nG02 X10. Y0. I5. J0. ,R2.\nG01 X20.\n",
        ),
        (
            "mitsubishi-m800",
            "G17 G01 X0. Y0. F300.\nG03 X10. Y0. I5. J0. ,R2.\nG01 X20.\n",
        ),
    ] {
        assert_eq!(findings(c, program), [], "{c}\n{program}");
    }
}

/// A removed claim makes the generator refuse the rule, and a changed claim
/// is drift that names the rule.
#[test]
fn a_removed_or_changed_claim_is_refused_or_drifts() {
    let c = "mitsubishi-m800";
    let all = facts(c);
    let is_it = |f: &ncfacts::Fact| f.subject == "D" && f.predicate == "same_block";
    let gone: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let err = generate(&spec(c), &gone).unwrap_err();
    assert!(err.contains("MITSUBISHI-M800-12"), "{err}");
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
        msgs.iter().any(|m| m.contains("MITSUBISHI-M800-12")),
        "{msgs:?}"
    );
}
