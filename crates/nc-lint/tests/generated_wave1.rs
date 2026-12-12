//! Tests of the generated rule sets of ncfacts wave 1 (CamCraftLabs#436): the committed
//! files match the generator, each rule fires on its faulty program and not on its
//! clean one, no named claim has drifted, every code a check acts on has its own
//! claim, and one good and one bad sample program per set. Our own tests.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The sets of this wave and their rule counts (docs/decisions/436-nc-lint-wave1.md).
const SETS: [(&str, usize); 4] = [
    ("brother-tc-s2d", 15),
    ("charmilles-wedm", 9),
    ("cincinnati-a2100di", 10),
    ("cincinnati-cl-laser", 11),
];

/// The controls of the wave that get no set (reasons in the decision file).
const SKIPPED: [&str; 6] = [
    "adtech-hc",
    "bridgeport-dx32",
    "brother-tc225",
    "buildbotics",
    "carvera",
    "charmilles-sinker",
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
    for (c, _) in SETS {
        let text = generate(&spec(c), &facts(c)).unwrap();
        assert_eq!(
            text,
            read(&format!("rules/generated/{c}.toml")),
            "{c}: run `nc-lint gen rules/generated/spec/{c}.toml --out rules/generated/{c}.toml`"
        );
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, count) in SETS {
        let set = generated(c);
        let sp = spec(c);
        assert_eq!(set.control, c);
        assert_eq!(set.rules.len(), count, "{c}: update the decision file");
        assert_eq!(set.rules.len(), sp.rules.len());
        for (rule, sr) in set.rules.iter().zip(&sp.rules) {
            assert_eq!(rule.id, sr.id);
            assert!(!rule.from_facts.is_empty(), "{} names no fact", rule.id);
            assert!(sr.why.is_some(), "{} has no why", rule.id);
            let fired = |text: &str| lint(text, &set).iter().any(|f| f.rule == rule.id);
            assert!(!fired(&sr.clean), "{} fires on its clean program", rule.id);
            assert!(
                fired(&sr.fault),
                "{} does not fire on its faulty program",
                rule.id
            );
        }
    }
}

#[test]
fn committed_rules_have_no_drift() {
    for (c, _) in SETS {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

#[test]
fn a_changed_claim_of_a_wave_set_is_drift() {
    let all = facts("cincinnati-a2100di");
    let changed: Vec<_> = all
        .iter()
        .cloned()
        .map(|mut f| {
            if f.subject == "M6" && f.predicate == "requires_word" && f.pdf_page == 141 {
                f.object = "H".into();
            }
            f
        })
        .collect();
    let msgs = drift(&generated("cincinnati-a2100di"), &changed);
    assert!(
        msgs.iter().any(|m| m.contains("CINCINNATI-A2100DI-03")),
        "{msgs:?}"
    );
}

/// Every code that a `claims` rule's check acts on has its own claim in the spec,
/// so the drift watch covers every code the rule can fire on (as for the sets of
/// CamCraftLabs#125).
#[test]
fn every_code_a_claims_rule_checks_has_its_own_claim() {
    let norm = |s: &str| {
        let (letter, num) = s.split_at(1);
        match num.parse::<u32>() {
            Ok(n) => format!("{letter}{n:02}"),
            Err(_) => s.to_string(),
        }
    };
    for (c, _) in SETS {
        for sr in spec(c).rules {
            if sr.predicate != "claims" {
                continue;
            }
            let value = toml::Value::Table(sr.check.clone().unwrap());
            let check: Check = value.try_into().unwrap();
            let codes: &[String] = match &check {
                Check::RequiresWord { triggers, .. } => triggers.as_slice(),
                Check::WordsTogether { triggers, .. } => triggers.as_slice(),
                Check::ForbiddenWhile { codes, .. } => codes.as_slice(),
                _ => continue,
            };
            for code in codes {
                assert!(
                    sr.claims.iter().any(|cl| norm(&cl.subject) == norm(code)),
                    "{}: the code {code} of the check has no claim of its own",
                    sr.id
                );
            }
        }
    }
}

#[test]
fn skipped_controls_have_data_but_no_set() {
    for c in SKIPPED {
        assert!(!facts(c).is_empty(), "{c}: no data");
        assert!(
            !root()
                .join(format!("rules/generated/spec/{c}.toml"))
                .exists(),
            "{c}: has a spec; update the decision file"
        );
    }
}

#[test]
fn wave_sets_are_built_in() {
    for (c, count) in SETS {
        let text = nc_lint::builtin::rules_toml(c).unwrap();
        assert_eq!(RuleSet::from_toml(text).unwrap().rules.len(), count);
    }
}

/// One good and one bad sample program for a set: the good program gives no
/// finding at all, and the bad one fires the named rule.
fn good_and_bad(control: &str, good: &str, bad: &str, rule: &str) {
    let set = generated(control);
    let found = lint(good, &set);
    assert!(
        found.is_empty(),
        "{control}: the good program gives {found:?}"
    );
    let found = lint(bad, &set);
    assert!(
        found.iter().any(|f| f.rule == rule),
        "{control}: {rule} does not fire on the bad program: {found:?}"
    );
}

#[test]
fn brother_tc_s2d_lints_a_good_and_a_bad_program() {
    let good = "G90 G17 G40\nT1 M06\nM03 S1500\nG00 X0 Y0\nG04 P500\n\
                G68 X0 Y0 R30.\nG01 X10. F200.\nG69\nM02\n";
    let bad = good.replace("G68 X0 Y0 R30.", "G68 X0 Y0");
    good_and_bad("brother-tc-s2d", good, &bad, "BROTHER-TC-S2D-10");
}

#[test]
fn charmilles_wedm_lints_a_good_and_a_bad_program() {
    let good = "G90 G92 X0 Y0\nG41 D1\nG01 X10. Y0\nG40 G01 X12.\nM98 P100\nM02\n";
    let bad = good.replace("M98 P100", "M98");
    good_and_bad("charmilles-wedm", good, &bad, "CHARMILLES-WEDM-03");
}

#[test]
fn cincinnati_a2100di_lints_a_good_and_a_bad_program() {
    let good = "G70 G90 G17\nT1 M6\nS1000 M3\nG0 X0 Y0\nG81 X1. Y1. Z-0.5 R0.1 F10.\n\
                X2. Y1.\nG80\nG1 X2. F20.\nG2 X3. Y1. I0.5 J0\nM2\n";
    let bad = good.replace(" R0.1", "");
    good_and_bad("cincinnati-a2100di", good, &bad, "CINCINNATI-A2100DI-06");
}

#[test]
fn cincinnati_cl_laser_lints_a_good_and_a_bad_program() {
    let good = "G90\nG00 X1. Y1.\nG04 P100\nG73 X5. Y5. D1.\nG01 X10. Y1.\nM30\n";
    let bad = good.replace("G73 X5. Y5. D1.", "G73 X5. Y5.");
    good_and_bad("cincinnati-cl-laser", good, &bad, "CINCINNATI-CL-LASER-06");
}
