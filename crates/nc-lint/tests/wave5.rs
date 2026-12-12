//! Tests of the wave 5 generated rule sets (CamCraftLabs#440): seven controls from
//! `data/ncfacts/` (three more are skipped, docs/decisions/440-nclint-wave5.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 5 and the number of rules of each set
/// (docs/decisions/440-nclint-wave5.md).
const WAVE5: [(&str, usize); 7] = [
    ("heidenhain-tnc7", 3),
    ("hurco-winmax", 14),
    ("knd-10m", 12),
    ("knd-k0t", 9),
    ("masso-g3", 10),
    ("mazak-eia-iso", 17),
    ("mazak-eia-iso-lathe", 11),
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
    for (c, _) in WAVE5 {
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
    for (c, n) in WAVE5 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE5 {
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
    for (c, _) in WAVE5 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object (a nose radius compensation claim
/// that lists G17/G18/G19 and G31). The drift watch then covers every code the
/// rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE5 {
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
/// gives exactly the expected finding. The tail closes the program where the
/// set checks the program frame (the Heidenhain ISO end block).
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str, &str); 7] = [
        (
            "heidenhain-tnc7",
            "%P1 G71 *\nN10 G98 L1*",
            "N20 G98*",
            "N99999999 %P1 G71 *\n",
            "HEIDENHAIN-TNC7-03",
        ),
        ("hurco-winmax", "G54.1 P1", "G54.1", "", "HURCO-WINMAX-07"),
        ("knd-10m", "M03 S1000", "M03 M08", "", "KND-10M-02"),
        (
            "knd-k0t",
            "G00 X10. Z5.",
            "G01 X12. U2. F100.",
            "",
            "KND-K0T-06",
        ),
        ("masso-g3", "T1 M06", "M06", "", "MASSO-G3-08"),
        (
            "mazak-eia-iso",
            "G40",
            "G40 G01 X2. F100.",
            "",
            "MAZAK-EIA-ISO-04",
        ),
        (
            "mazak-eia-iso-lathe",
            "G00 X0. Z5.",
            "G00 G83 X0. Z-10. Q2000 F0.1",
            "",
            "MAZAK-EIA-ISO-LATHE-07",
        ),
    ];
    for (c, good, bad, tail, rule) in samples {
        let set = generated(c);
        let program = format!("{good}\n{bad}\n{tail}");
        let line = good.lines().count() + 1;
        let found: Vec<(usize, String)> = lint(&program, &set)
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        assert_eq!(found, vec![(line, rule.to_string())], "{c}");
    }
}

/// MASSO compensation works in G17 only, whichever comes first: the plane or
/// the compensation code. Both engines must refuse each order.
#[test]
fn masso_refuses_compensation_outside_the_xy_plane_in_either_order() {
    let set = generated("masso-g3");
    let foldin = camcraft_nclint::RuleSet::builtin("masso-g3").unwrap();
    for (program, want) in [
        ("G18\nG41\nG01 X1. F100.\n", vec![(2, "MASSO-G3-10")]),
        ("G19\nG00 X0.\nG42\n", vec![(3, "MASSO-G3-10")]),
        ("G18 G41\n", vec![(1, "MASSO-G3-07")]),
        ("G41 G18\n", vec![(1, "MASSO-G3-07")]),
        ("G41\nG18\nG01 X1. F100.\n", vec![(2, "MASSO-G3-07")]),
        ("G42\nG19\n", vec![(2, "MASSO-G3-07")]),
        // G17 is active when compensation turns on: by default, or selected again.
        ("G41\nG01 X1. F100.\n", vec![]),
        ("G18\nG17\nG41\n", vec![]),
        ("G18\nG17 G41\n", vec![]),
        ("G41\nG40\nG18\n", vec![]),
    ] {
        let found = lint(program, &set);
        let found: Vec<_> = found.iter().map(|f| (f.line, f.rule.as_str())).collect();
        assert_eq!(found, want, "{program}");
        let copy = camcraft_nclint::lint(program, &foldin);
        let copy: Vec<_> = copy.iter().map(|f| (f.line, f.rule.as_str())).collect();
        assert_eq!(copy, want, "fold-in: {program}");
    }
}

/// A removed claim makes the generator refuse the rule, and a changed claim
/// is drift that names the rule.
#[test]
fn a_removed_or_changed_claim_is_refused_or_drifts() {
    let c = "knd-10m";
    let all = facts(c);
    let is_it = |f: &ncfacts::Fact| f.subject == "G87" && f.predicate == "conflicts_with";
    let gone: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let err = generate(&spec(c), &gone).unwrap_err();
    assert!(err.contains("KND-10M-08"), "{err}");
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
    assert!(msgs.iter().any(|m| m.contains("KND-10M-08")), "{msgs:?}");
}
