//! Tests of the wave 11 generated rule sets (CamCraftLabs#447): five controls from
//! `data/ncfacts/` (fanuc-16i-18i-mb and fanuc-21i-mb already have their sets from
//! CamCraftLabs#363, and three controls are skipped, docs/decisions/447-nclint-wave11.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 11 and the number of rules of each set
/// (docs/decisions/447-nclint-wave11.md).
const WAVE11: [(&str, usize); 5] = [
    ("fanuc-16i-18i-tb", 13),
    ("fanuc-20-ta", 6),
    ("fluidnc", 3),
    ("heidenhain-millplus", 12),
    ("heidenhain-tnc415", 6),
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

/// The rule ids that a program gives, sorted.
fn ids(control: &str, program: &str) -> Vec<String> {
    let mut ids: Vec<String> = lint(program, &generated(control))
        .into_iter()
        .map(|f| f.rule)
        .collect();
    ids.sort();
    ids
}

#[test]
fn committed_files_are_what_the_generator_writes() {
    for (c, _) in WAVE11 {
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
    for (c, n) in WAVE11 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_set_is_built_in() {
    for (c, _) in WAVE11 {
        assert!(nc_lint::builtin::rules_toml(c).is_some(), "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE11 {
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
    for (c, _) in WAVE11 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject (alone or with a word), or in its object. The drift
/// watch then covers every code the rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE11 {
        for sr in spec(c).rules {
            if sr.predicate != "claims" {
                continue;
            }
            let value = toml::Value::Table(sr.check.clone().unwrap());
            let check: Check = value.try_into().unwrap();
            let codes: Vec<String> = match &check {
                Check::RequiresWord { triggers, .. } => triggers.clone(),
                Check::WordsTogether { triggers, .. } => triggers.clone(),
                Check::ForbiddenWhile { codes, .. }
                | Check::OnlyGCode { codes }
                | Check::ProgramEnd { codes, .. } => codes.clone(),
                Check::SameGroup { groups } => groups.concat(),
                _ => continue,
            };
            for code in &codes {
                assert!(
                    sr.claims.iter().any(|cl| {
                        cl.subject.split(' ').next() == Some(code.as_str())
                            || cl.object.contains(code.as_str())
                    }),
                    "{}: the code {code} of the check is named by no claim",
                    sr.id
                );
            }
        }
    }
}

/// A sample program of each control: the good lines lint clean, the bad line
/// gives exactly the expected finding. The TNC 415 program ends with M02, as
/// rule 01 of that set asks.
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str, &str); 5] = [
        (
            "fanuc-16i-18i-tb",
            "G00 X20. Z2.",
            "G68 G00 X20. Z2.",
            "",
            "FANUC-16I-18I-TB-01",
        ),
        (
            "fanuc-20-ta",
            "G01 X20. Z-10. F0.2",
            "G00 G01 X20. Z2.",
            "",
            "FANUC-20-TA-03",
        ),
        ("fluidnc", "G1 X10 F500", "G0 G1 X10", "", "FLUIDNC-01"),
        (
            "heidenhain-millplus",
            "N10 G81 Y2 Z-10 F100 S1000",
            "N20 G81 Y2 F100 S1000",
            "",
            "HEIDENHAIN-MILLPLUS-02",
        ),
        (
            "heidenhain-tnc415",
            "N10 G01 X+10 Y+0 F200 *",
            "N20 G04 *",
            "N30 M02 *\n",
            "HEIDENHAIN-TNC415-06",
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

/// FluidNC error 22 (p.8): every G1, G2 or G3 line in G93 needs F, and a rapid G0
/// does not (G93 does not apply to G0, p.8). Back in G94 no F is needed.
#[test]
fn fluidnc_inverse_time_needs_f_on_every_feed_move_only() {
    let r = "FLUIDNC-03";
    assert_eq!(ids("fluidnc", "G93\nG2 X10 Y0 I5 J0\n"), [r]);
    assert_eq!(
        ids("fluidnc", "G93\nG0 X10\nG1 X20 F10\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        ids("fluidnc", "G93\nG1 X1 F20\nG94\nG1 X2\n"),
        Vec::<String>::new()
    );
}

/// The 20-TA group rule leaves out the codes claimed for one G code system only
/// (p.49): G90 (absolute input, system B) is in no group of the rule, so `G90 G01`
/// is no finding, and `G32` (system A threading) is not paired with G01.
#[test]
fn fanuc_20_ta_groups_keep_only_codes_of_all_three_systems() {
    assert_eq!(
        ids("fanuc-20-ta", "G90 G01 X20. F0.2\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        ids("fanuc-20-ta", "G01 G32 Z-10. F1.5\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        ids("fanuc-20-ta", "G98 G99 G01 X20. F0.2\n"),
        ["FANUC-20-TA-03"]
    );
}

/// MillPlus parameter words (I2=, N1=) make a block a macro statement to the
/// tokenizer, so no rule reads it; plain blocks are read word by word.
#[test]
fn millplus_parameter_word_blocks_are_not_read() {
    assert_eq!(
        ids("heidenhain-millplus", "N10 G62 I2=0\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        ids("heidenhain-millplus", "N10 G83 Z-30\n"),
        [
            "HEIDENHAIN-MILLPLUS-06",
            "HEIDENHAIN-MILLPLUS-07",
            "HEIDENHAIN-MILLPLUS-08"
        ]
    );
}

/// TNC 415 radius compensation: started and cancelled on straight moves is clean;
/// G06 (tangential arc) and G12 (polar arc) may carry it (p.151, p.161).
#[test]
fn tnc415_compensation_rules_leave_g06_and_g12_alone() {
    let end = "N99 M02 *\n";
    assert_eq!(
        ids(
            "heidenhain-tnc415",
            &format!("N10 G42 G06 X+5 Y+5 *\n{end}")
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        ids(
            "heidenhain-tnc415",
            &format!("N10 G40 G03 X+5 Y+5 R+5 *\n{end}")
        ),
        ["HEIDENHAIN-TNC415-03"]
    );
    assert_eq!(
        ids("heidenhain-tnc415", "N10 G00 Z+50 *\n"),
        ["HEIDENHAIN-TNC415-01"]
    );
}
