//! Tests of the wave 4 generated rule sets (CamCraftLabs#439): seven controls from
//! `data/ncfacts/` (three more are skipped, docs/decisions/439-nclint-wave4.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 4 and the number of rules of each set
/// (docs/decisions/439-nclint-wave4.md).
const WAVE4: [(&str, usize); 7] = [
    ("fanuc-macro-b", 4),
    ("g2core", 5),
    ("gsk-218m", 8),
    ("gsk-980tb", 13),
    ("haas-classic-lathe", 16),
    ("haas-classic-mill", 15),
    ("heidenhain-itnc530", 13),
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
    for (c, _) in WAVE4 {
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
    for (c, n) in WAVE4 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE4 {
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
    for (c, _) in WAVE4 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object (a `cutter-comp` claim that lists
/// G71-G76 and G92). The drift watch then covers every code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE4 {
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
/// set checks the program frame (the Heidenhain ISO `M2` and end block).
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str, &str); 7] = [
        (
            "fanuc-macro-b",
            "G65 P9010 A1. B2.",
            "G65 A1. B2.",
            "",
            "FANUC-MACRO-B-01",
        ),
        ("g2core", "G4 P0.5", "G4", "", "G2CORE-02"),
        ("gsk-218m", "G21", "G90 G21", "", "GSK-218M-03"),
        ("gsk-980tb", "M98 P1000", "M98", "", "GSK-980TB-07"),
        (
            "haas-classic-lathe",
            "G70 P10 Q20",
            "G70 P10",
            "",
            "HAAS-CLASSIC-LATHE-05",
        ),
        (
            "haas-classic-mill",
            "T1 M06",
            "M08 M03",
            "",
            "HAAS-CLASSIC-MILL-02",
        ),
        (
            "heidenhain-itnc530",
            "%P1 G71 *\nN10 G98 L1*",
            "N20 G98*",
            "N30 M2*\nN99999999 %P1 G71 *\n",
            "HEIDENHAIN-ITNC530-07",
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

/// A code that conflicts with compensation is also refused in the block that
/// switches compensation on, not only in a later block. The same block with
/// G40, or with a code that has no conflict, is clean.
#[test]
fn a_conflict_with_compensation_is_found_in_the_block_that_turns_it_on() {
    let cases = [
        (
            "haas-classic-mill",
            "HAAS-CLASSIC-MILL-13",
            "G18 G41 D1 G01 X1. F10.",
            true,
        ),
        (
            "haas-classic-mill",
            "HAAS-CLASSIC-MILL-13",
            "G42 D1 G19 G01 Y1. F10.",
            true,
        ),
        (
            "haas-classic-mill",
            "HAAS-CLASSIC-MILL-13",
            "G17 G41 D1 G01 X1. F10.",
            false,
        ),
        (
            "haas-classic-mill",
            "HAAS-CLASSIC-MILL-13",
            "G18 G40 G01 X1. F10.",
            false,
        ),
        ("gsk-980tb", "GSK-980TB-12", "G42 G92 X9. Z-20. F1.5", true),
        ("gsk-980tb", "GSK-980TB-12", "G40 G92 X9. Z-20. F1.5", false),
    ];
    for (c, rule, block, expected) in cases {
        let lines: Vec<usize> = lint(&format!("{block}\n"), &generated(c))
            .into_iter()
            .filter(|f| f.rule == rule)
            .map(|f| f.line)
            .collect();
        let want: Vec<usize> = if expected { vec![1] } else { vec![] };
        assert_eq!(lines, want, "{rule}: {block}");
    }
}

/// On the Haas mill, compensation and a plane other than G17 conflict in either
/// order, and one fault gives one finding. The fold-in engine agrees.
#[test]
fn the_haas_mill_refuses_compensation_outside_the_xy_plane_in_both_orders() {
    let set = generated("haas-classic-mill");
    let foldin = camcraft_nclint::RuleSet::builtin("haas-classic-mill").unwrap();
    let found = |program: &str| -> Vec<(usize, String)> {
        let labs: Vec<_> = lint(program, &set)
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        let other: Vec<_> = camcraft_nclint::lint(program, &foldin)
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        assert_eq!(labs, other, "{program}");
        labs
    };
    for comp in ["G41", "G42"] {
        for plane in ["G18", "G19"] {
            let on = format!("{comp} D1 G01 X1. F10.");
            for (program, line, rule) in [
                (format!("{plane}\n{on}\n"), 2, "HAAS-CLASSIC-MILL-15"),
                (format!("{on}\n{plane}\n"), 2, "HAAS-CLASSIC-MILL-13"),
                (
                    format!("{plane}\n{plane} {on}\n"),
                    2,
                    "HAAS-CLASSIC-MILL-13",
                ),
            ] {
                assert_eq!(found(&program), [(line, rule.to_string())], "{program}");
            }
            for program in [
                format!("{plane}\nG17\n{on}\n"),
                format!("{plane}\nG17 {on}\n"),
                format!("{on}\nG40 X2.\n{plane}\n"),
            ] {
                assert_eq!(found(&program), [], "{program}");
            }
        }
    }
}

/// The Haas lathe claims of G74, G75, G76 and G92 name a conflict with
/// compensation in general: each is refused with G41 or G42 in its own block and
/// in a later block. The claims of G70 to G73 speak of compensation that is
/// active before the call, so those are refused in a later block only.
#[test]
fn the_haas_lathe_cycles_are_refused_with_compensation_as_their_claims_say() {
    let set = generated("haas-classic-lathe");
    let lines = |program: &str, rule: &str| -> Vec<usize> {
        lint(program, &set)
            .into_iter()
            .filter(|f| f.rule == rule)
            .map(|f| f.line)
            .collect()
    };
    let cycles = [
        ("G70 P10 Q20", "HAAS-CLASSIC-LATHE-08", false),
        ("G71 P10 Q20 U0.01", "HAAS-CLASSIC-LATHE-08", false),
        ("G72 P10 Q20 U0.01", "HAAS-CLASSIC-LATHE-08", false),
        ("G73 P10 Q20 U0.01", "HAAS-CLASSIC-LATHE-08", false),
        ("G74 Z-1. K0.1 F0.01", "HAAS-CLASSIC-LATHE-16", true),
        ("G75 X0.5 I0.1 F0.01", "HAAS-CLASSIC-LATHE-16", true),
        ("G76 X0.9 Z-1. F0.0625", "HAAS-CLASSIC-LATHE-16", true),
        ("G92 X0.9 Z-1. F0.0625", "HAAS-CLASSIC-LATHE-16", true),
    ];
    for (cycle, rule, same_block) in cycles {
        for comp in ["G41", "G42"] {
            let together = if same_block { vec![1] } else { vec![] };
            assert_eq!(
                lines(&format!("{comp} {cycle}\n"), rule),
                together,
                "{comp} {cycle}"
            );
            let on = format!("{comp} G01 X1. Z0. F0.01\n");
            assert_eq!(lines(&format!("{on}{cycle}\n"), rule), [2], "{cycle}");
            let off = format!("{on}G40 {cycle}\n");
            assert!(lines(&off, rule).is_empty(), "G40 {cycle}");
        }
    }
}

/// A removed claim makes the generator refuse the rule, and a changed claim
/// is drift that names the rule.
#[test]
fn a_removed_or_changed_claim_is_refused_or_drifts() {
    let c = "gsk-980tb";
    let all = facts(c);
    let is_it = |f: &ncfacts::Fact| f.subject == "X" && f.predicate == "conflicts_with";
    let gone: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let err = generate(&spec(c), &gone).unwrap_err();
    assert!(err.contains("GSK-980TB-10"), "{err}");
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
    assert!(msgs.iter().any(|m| m.contains("GSK-980TB-10")), "{msgs:?}");
}
