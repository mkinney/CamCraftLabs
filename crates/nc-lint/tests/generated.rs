//! Tests of the generated rule sets (CamCraftLabs#8 and #125): the committed
//! files match the generator, each rule fires on its faulty program and not on
//! its clean one, drift in the facts is caught, and the retired hand-written
//! files are empty pointers to the generated sets.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// Every generated set: each spec in `rules/generated/spec/` (a new set is tested
/// as soon as its spec is there, CamCraftLabs#363).
fn controls() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root().join("rules/generated/spec"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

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
    for c in controls() {
        let c = c.as_str();
        let text = generate(&spec(c), &facts(c)).unwrap();
        assert_eq!(
            text,
            read(&format!("rules/generated/{c}.toml")),
            "{c}: run `nc-lint gen rules/generated/spec/{c}.toml > rules/generated/{c}.toml`"
        );
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for c in controls() {
        let set = generated(&c);
        let sp = spec(&c);
        assert_eq!(set.rules.len(), sp.rules.len());
        for (rule, sr) in set.rules.iter().zip(&sp.rules) {
            assert_eq!(rule.id, sr.id);
            assert!(!rule.from_facts.is_empty(), "{} names no fact", rule.id);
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
    for c in controls() {
        assert_eq!(drift(&generated(&c), &facts(&c)), Vec::<String>::new());
    }
}

#[test]
fn a_removed_changed_or_moved_fact_is_drift() {
    let set = generated("haas-ngc-mill");
    let all = facts("haas-ngc-mill");
    // G01 needs F on page 238.
    let is_it = |f: &ncfacts::Fact| {
        f.subject == "G01" && f.predicate == "requires_word" && f.pdf_page == 238
    };
    let removed: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let msgs = drift(&set, &removed);
    assert!(
        msgs.iter()
            .any(|m| m.contains("HAAS-NGC-MILL-04") && m.contains("G01")),
        "{msgs:?}"
    );
    for edit in [
        (|f: &mut ncfacts::Fact| f.object = "S".into()) as fn(&mut ncfacts::Fact),
        |f| f.pdf_page = 239,
    ] {
        let changed: Vec<_> = all
            .iter()
            .cloned()
            .map(|mut f| {
                if is_it(&f) {
                    edit(&mut f);
                }
                f
            })
            .collect();
        assert!(!drift(&set, &changed).is_empty());
    }
}

#[test]
fn hand_written_rule_sets_are_retired_and_generated_counts_match_decision() {
    const EXPECTED: [(&str, usize); 11] = [
        ("fanuc-0if-mc", 10),
        ("grbl", 10),
        ("grblhal", 13),
        ("haas-ngc-mill", 10),
        ("heidenhain-tnc640", 9),
        ("linuxcnc", 26),
        ("mach4", 10),
        ("sinumerik-810m", 13),
        ("sinumerik-840d", 9),
        ("tinyg", 8),
        ("tormach-pathpilot", 22),
    ];
    let mut total = 0;
    for (control, count) in EXPECTED {
        let hand = RuleSet::from_toml(&read(&format!("rules/{control}.toml")));
        assert!(
            hand.is_err_and(|e| e.contains("no rule")),
            "{control} hand-written file still has rules"
        );
        let generated = generated(control);
        assert_eq!(generated.rules.len(), count, "{control} generated count");
        total += generated.rules.len();
    }
    assert_eq!(
        total, 140,
        "update docs/decisions/125-generated-sets-beyond-pilot.md"
    );
}

/// Pilot controls: the generated rules still cover all 20 rules their retired
/// pointers named.
#[test]
fn pilot_coverage_is_what_the_decision_file_says() {
    let n = |c: &str| generated(c).rules.len();
    assert_eq!((n("haas-ngc-mill"), n("fanuc-0if-mc")), (10, 10));
}

/// An `alarm_if` claim is a negative test: the faulty program of a rule that rests
/// on one must fire the rule, and every `alarm_if` claim it names must be in the data.
#[test]
fn alarm_if_claims_are_negative_tests_that_fire_their_rule() {
    let mut alarms = 0;
    for c in controls() {
        let set = generated(&c);
        let sp = spec(&c);
        let all = facts(&c);
        for (rule, sr) in set.rules.iter().zip(&sp.rules) {
            for cl in sr.claims.iter().filter(|cl| cl.predicate == "alarm_if") {
                alarms += 1;
                let in_data = all.iter().any(|f| {
                    f.subject == cl.subject
                        && f.qualifier == cl.qualifier
                        && f.object == cl.object
                        && f.pdf_page == cl.page
                        && f.predicate == "alarm_if"
                        && f.trust.is_verified()
                });
                assert!(
                    in_data,
                    "{}: alarm claim {} is not in the data",
                    rule.id, cl.object
                );
                assert!(
                    lint(&sr.fault, &set).iter().any(|f| f.rule == rule.id),
                    "{}: the program for `{}` does not fire the rule",
                    rule.id,
                    cl.object
                );
            }
        }
    }
    assert_eq!(alarms, 133, "update the decision file with the new count");
}

/// True when a claim names `code`: its subject is the code, alone or with a word letter
/// (`G32 K`), or it is a `conflicts_with` claim that lists the code in its object
/// (`fixed-cycle` conflicts with `G41, G42 cutter radius compensation`). Codes are
/// compared whole, so `G31` does not name `G03`.
fn names_code(subject: &str, predicate: &str, object: &str, code: &str) -> bool {
    // The data keys codes as `G1` or `M6`, the checks as `G01` or `M06`;
    // compare them in one form.
    let norm = |s: &str| match s.get(1..).map(str::parse::<u32>) {
        Some(Ok(n)) => format!("{}{n:02}", &s[..1]),
        _ => s.to_string(),
    };
    let is_code = |s: &str| norm(s) == norm(code);
    subject.split(' ').next().is_some_and(is_code)
        || predicate == "conflicts_with" && object.split([' ', ',', '-']).any(is_code)
}

#[test]
fn a_claim_names_whole_codes_only() {
    let conflict = |object, code| names_code("fixed-cycle", "conflicts_with", object, code);
    assert!(names_code("G1", "requires_word", "F", "G01"));
    assert!(names_code("G32 K", "conflicts_with", "G32 A", "G32"));
    assert!(conflict("G41, G42 cutter radius compensation", "G42"));
    // Both ends of a range are named, the codes between them are not.
    assert!(conflict("G13, G31-G31.3", "G31"));
    assert!(!conflict("G73-G89", "G81"));
    assert!(!conflict("G31, G37.1", "G03"));
    assert!(!conflict("G31, G37.1", "G37"));
    // Only a conflict lists codes in its object.
    assert!(!names_code("G91", "note", "use G28 first", "G28"));
}

/// Every code that a `claims` rule's check acts on - the `codes` of a
/// `forbidden_while` and the `triggers` of a `requires_word` or
/// `words_together` check - is named by a claim in the spec, so the drift watch
/// covers every code the rule can fire on (review of PR #126).
#[test]
fn every_code_a_claims_rule_checks_has_its_own_claim() {
    for c in controls() {
        for sr in spec(&c).rules {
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
                    sr.claims.iter().any(|cl| names_code(
                        &cl.subject,
                        &cl.predicate,
                        &cl.object,
                        code
                    )),
                    "{}: the code {code} of the check has no claim of its own",
                    sr.id
                );
            }
        }
    }
}

/// A fact raised to `machine-confirmed` — the flow the contributing guide documents —
/// still generates the committed rules: every trust level counts as verified
/// (CamCraftLabs#91, review of PR #104).
#[test]
fn raised_facts_still_generate_the_committed_rules() {
    let raised: Vec<ncfacts::Fact> = facts("linuxcnc")
        .into_iter()
        .map(|mut f| {
            f.trust = ncfacts::Trust::MachineConfirmed;
            f
        })
        .collect();
    let text = generate(&spec("linuxcnc"), &raised).unwrap();
    assert_eq!(text, read("rules/generated/linuxcnc.toml"));
}

#[test]
fn a_claims_rule_with_a_missing_or_changed_claim_is_refused_or_drifts() {
    let sp = spec("linuxcnc");
    let all = facts("linuxcnc");
    // The claim is gone: the generator refuses to write the rule.
    let gone: Vec<_> = all
        .iter()
        .filter(|f| !(f.subject == "G1" && f.pdf_page == 932 && f.object.contains("feed")))
        .cloned()
        .collect();
    let err = generate(&sp, &gone).unwrap_err();
    assert!(err.contains("LINUXCNC-01"), "{err}");
    // The claim text changed after the file was written: drift names the rule.
    let changed: Vec<_> = all
        .iter()
        .cloned()
        .map(|mut f| {
            if f.subject == "M6" && f.pdf_page == 606 && f.predicate == "alarm_if" {
                f.object = "something else".into();
            }
            f
        })
        .collect();
    let msgs = drift(&generated("linuxcnc"), &changed);
    assert!(msgs.iter().any(|m| m.contains("LINUXCNC-26")), "{msgs:?}");
}

#[test]
fn a_claims_rule_needs_a_check_and_a_claim() {
    let text = |extra: &str| {
        format!(
            "control = \"x\"\ntitle = \"x\"\n[docs]\n[[rule]]\nid = \"R\"\npredicate = \"claims\"\npage = 1\n{extra}clean = \"\"\nfault = \"\"\n"
        )
    };
    let none = Spec::from_toml(&text("")).unwrap();
    assert!(generate(&none, &[]).unwrap_err().contains("check"));
    let no_claim = Spec::from_toml(&text("check = { kind = \"full_circle_r\" }\n")).unwrap();
    assert!(generate(&no_claim, &[]).unwrap_err().contains("claim"));
}

/// The decision record of the 17 `alarm_if` lines: the owner confirmed and
/// adopted the decision on 2026-12-08 in comment 7519872165 on PR #126, so the
/// decision file (its front matter is the line of the decision index) and section
/// e of the audit doc record the confirmation and carry none of the
/// pending-decision text (review of PR #126 at 337afc5, BLOCKER 1).
#[test]
fn the_alarm_if_decision_record_records_the_owner_confirmation() {
    let docs = [
        "docs/decisions/8-rules-from-ncfacts-pilot-coverage.md",
        "docs/ncfacts-audit.md",
    ];
    for rel in docs {
        let doc = read(rel);
        assert!(
            doc.contains("7519872165"),
            "{rel}: the owner's confirmation comment 7519872165 is not recorded"
        );
        for stale in [
            "must not merge",
            "neither confirmed nor reversed",
            "no recorded decision",
            "pending the owner's confirmation",
        ] {
            assert!(
                !doc.contains(stale),
                "{rel}: the stale decision text {stale:?} remains after the owner's confirmation"
            );
        }
    }
}
