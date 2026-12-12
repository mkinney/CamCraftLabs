//! Tests of the wave 12 generated rule sets (CamCraftLabs#448): ten controls from
//! `data/ncfacts/` (docs/decisions/448-nclint-wave12.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 12 and the number of rules of each set
/// (docs/decisions/448-nclint-wave12.md).
const WAVE12: [(&str, usize); 10] = [
    ("knd-k100ti", 12),
    ("kse-pca", 2),
    ("lnc-mill", 3),
    ("matcam-waterjet", 5),
    ("mazak-preview-laser", 5),
    ("mazak-smoothg-lathe", 9),
    ("mazak-smoothx", 12),
    ("milltronics-centurion7", 7),
    ("mitsubishi-m700v-lathe", 6),
    ("mitsubishi-m700v-mc", 7),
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
    for (c, _) in WAVE12 {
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
    for (c, n) in WAVE12 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE12 {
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
    for (c, _) in WAVE12 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object. The drift watch then covers every
/// code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE12 {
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
    let samples: [(&str, &str, &str, &str); 10] = [
        (
            "knd-k100ti",
            "G00 X20. Z2.",
            "M03 M08 S1000",
            "KND-K100TI-02",
        ),
        ("kse-pca", "G04 X1.", "G04", "KSE-PCA-02"),
        (
            "lnc-mill",
            "G90 G00 X0. Y0.",
            "G90 G91 G00 X0. Y0.",
            "LNC-MILL-01",
        ),
        (
            "matcam-waterjet",
            "G83 R0.1 Z-0.5 D0.1 F10.",
            "G83 Z-0.5 D0.1 F10.",
            "MATCAM-WATERJET-01",
        ),
        (
            "mazak-preview-laser",
            "G01 X20. F1000.",
            "G40 G02 X10. Y10. I5. J0.",
            "MAZAK-PREVIEW-LASER-02",
        ),
        (
            "mazak-smoothg-lathe",
            "G97 S500",
            "G18 G12.1",
            "MAZAK-SMOOTHG-LATHE-02",
        ),
        (
            "mazak-smoothx",
            "G43 H1 Z5.",
            "G43 H1 H2 Z5.",
            "MAZAK-SMOOTHX-10",
        ),
        (
            "milltronics-centurion7",
            "G93\nG01 X1. F20.",
            "G01 Y1.",
            "MILLTRONICS-CENTURION7-01",
        ),
        (
            "mitsubishi-m700v-lathe",
            "G97 S1500 M03",
            "T1.01",
            "MITSUBISHI-M700V-LATHE-06",
        ),
        (
            "mitsubishi-m700v-mc",
            "G00 X0. C0.",
            "G00 G07.1 C30.",
            "MITSUBISHI-M700V-MC-02",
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

/// G90 and G91 may alternate in one SmoothX block to qualify single axis words
/// (p. 48), so group 03 is not in the group rule: such a block lints clean.
#[test]
fn smoothx_allows_g90_and_g91_in_one_block() {
    assert_eq!(
        rule_ids("mazak-smoothx", "G90 X10. G91 Y5.\n"),
        Vec::<String>::new()
    );
}

/// The hole counts of G35 and G37.1 must be given and not zero (pp. 247 and 249):
/// zero is refused like a missing word, by the rule of that word.
#[test]
fn smoothx_hole_counts_must_not_be_zero() {
    assert_eq!(
        rule_ids("mazak-smoothx", "G35 X0. Y0. I50. J0. K0\n"),
        ["MAZAK-SMOOTHX-04"]
    );
    assert_eq!(
        rule_ids("mazak-smoothx", "G37.1 X0. Y0. I10. P0 J10. K3\n"),
        ["MAZAK-SMOOTHX-05"]
    );
    assert_eq!(
        rule_ids("mazak-smoothx", "G37.1 X0. Y0. I10. J10.\n"),
        ["MAZAK-SMOOTHX-05", "MAZAK-SMOOTHX-06"]
    );
}

/// With another group 00 code later in the block only the later code runs (pp. 247,
/// 249): `G35 G04 P1` and `G37.1 G04 P1` are a dwell and need no hole count. Written
/// the other way round, the hole pattern runs and its count is still required.
#[test]
fn smoothx_hole_pattern_cancelled_by_a_later_group_00_code_needs_no_count() {
    let c = "mazak-smoothx";
    assert_eq!(rule_ids(c, "G35 G04 P1\n"), Vec::<String>::new());
    assert_eq!(rule_ids(c, "G37.1 G04 P1\n"), Vec::<String>::new());
    assert_eq!(
        rule_ids(c, "G35 G37.1 X0. Y0. I10. P5 J10. K3\n"),
        Vec::<String>::new()
    );
    assert_eq!(rule_ids(c, "G04 P1 G35\n"), ["MAZAK-SMOOTHX-04"]);
    assert_eq!(
        rule_ids(c, "G04 X1. G37.1\n"),
        ["MAZAK-SMOOTHX-05", "MAZAK-SMOOTHX-06"]
    );
    assert_eq!(rule_ids(c, "G37.1 G04 G35 X0. Y0.\n"), ["MAZAK-SMOOTHX-04"]);
}

/// The `superseded_by` list of each SmoothX rule is the set of verified group 00
/// claims of the data, so a claim added or dropped there shows here.
#[test]
fn smoothx_superseded_by_is_the_verified_group_00_list() {
    let c = "mazak-smoothx";
    let want: std::collections::BTreeSet<String> = facts(c)
        .into_iter()
        .filter(|f| f.predicate == "in_modal_group" && f.object == "00")
        .filter(|f| f.trust.is_verified() && f.subject.starts_with('G'))
        .map(|f| f.subject)
        .collect();
    let mut seen = 0;
    for rule in generated(c).rules {
        if let Check::RequiresWord { superseded_by, .. } = &rule.check
            && !superseded_by.is_empty()
        {
            let got: std::collections::BTreeSet<String> = superseded_by.iter().cloned().collect();
            assert_eq!(got, want, "{}", rule.id);
            seen += 1;
        }
    }
    assert_eq!(seen, 3);
}

/// A punch tapping block needs Z (or X), R, F and I (pp. 223 to 228): each missing
/// word is its own finding, and F may come from an earlier block.
#[test]
fn smoothg_punch_tapping_needs_each_word() {
    let c = "mazak-smoothg-lathe";
    assert_eq!(
        rule_ids(c, "G84.5 Z-10. R2. F1. I1.\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        rule_ids(c, "G88.8\n"),
        [
            "MAZAK-SMOOTHG-LATHE-06",
            "MAZAK-SMOOTHG-LATHE-07",
            "MAZAK-SMOOTHG-LATHE-08",
            "MAZAK-SMOOTHG-LATHE-09",
        ]
    );
    assert_eq!(
        rule_ids(c, "F1.\nG84.6 Z-10. R2. I1.\n"),
        Vec::<String>::new()
    );
}

/// The KND G31 rule reads the compensation state of earlier blocks: G31 after G40
/// is clean, G31 while G41 or G42 is on is refused.
#[test]
fn knd_skip_is_refused_only_while_compensation_is_on() {
    let c = "knd-k100ti";
    assert_eq!(
        rule_ids(c, "G42 G01 X20. F0.2\nG40 G00 X30.\nG31 Z-10. F0.1\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        rule_ids(c, "G42 G01 X20. F0.2\nG31 Z-10. F0.1\n"),
        ["KND-K100TI-12"]
    );
}
