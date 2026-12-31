//! The modal groups of the Okuma OSP-P300 for machining centres (CamCraftLabs#1611): which
//! pairs of codes in one block give a finding, and which groups are open
//! (docs/decisions/1611-okuma-osp-p300m.md). The programs are our own, written from the
//! claims of `data/ncfacts/okuma-osp-p300m.jsonl`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use nc_lint::generate::Spec;
use nc_lint::{RuleSet, lint};

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(rel)).unwrap()
}

fn facts() -> Vec<ncfacts::Fact> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    ncfacts::load_file(&root.join("data/ncfacts/okuma-osp-p300m.jsonl")).unwrap()
}

fn spec() -> Spec {
    Spec::from_toml(&read("rules/generated/spec/okuma-osp-p300m.toml")).unwrap()
}

fn found(program: &str) -> Vec<(usize, String)> {
    let set = RuleSet::from_toml(&read("rules/generated/okuma-osp-p300m.toml")).unwrap();
    let findings = lint(program, &set).into_iter();
    findings.map(|f| (f.line, f.rule)).collect()
}

/// The program gives exactly one finding: rule `OKUMA-OSP-P300M-<number>` on this line.
fn one(program: &str, line: usize, number: &str) {
    let want = vec![(line, format!("OKUMA-OSP-P300M-{number}"))];
    assert_eq!(found(program), want, "{program}");
}

fn clean(program: &str) {
    assert_eq!(found(program), vec![], "{program}");
}

/// The groups of rule 01 that are not in the first part: an off code with its on code, or two
/// modes of one function (pp. 288, 290 and 292). In two blocks the pair is right.
#[test]
fn off_and_on_in_one_block() {
    for pair in [
        "G37 G38",
        "G176 G177",
        "G174 G175",
        "G170 G171",
        "G169 G170",
        "G169 G171",
        "G130 G131",
        "G468 G469",
        "G444 G445",
        "G452 G453",
        "G454 G455",
        "G462 G463",
        "G460 G461",
        "G473 G474",
        "G604 G605",
        "G616 G617",
    ] {
        one(&format!("{pair}\nM30\n"), 1, "01");
        clean(&format!("{}\nM30\n", pair.replace(' ', "\n")));
    }
}

/// Group 91 has three functions: only the off and on code of one function contradict each other.
#[test]
fn group_91_is_compared_by_function() {
    for pair in ["G141 G142", "G148 G149", "G154 G155"] {
        one(&format!("{pair}\nM30\n"), 1, "24");
        clean(&format!("{}\nM30\n", pair.replace(' ', "\n")));
    }
    clean("G141 G148 G154\nM30\n");
    clean("G141 G149 G154\nM30\n");
}

/// The opening line of a program turns several things off in one block. The codes that the
/// facts mark as active at power-on are active together, so a block with all of them is right
/// (G10 stands alone, p. 66).
#[test]
fn an_opening_line_that_turns_things_off_gets_no_finding() {
    clean("G17 G40 G80 G90\nM30\n");
    clean("G00 G17 G40 G43 G50 G53 G64 G80 G90 G94\nM30\n");
    clean("G130 G141 G148 G154 G170 G174 G176\nM30\n");
    clean("G37 G68 G444 G452 G460 G462 G468 G473 G604 G616\nM30\n");
    let facts = facts();
    let on: BTreeSet<&str> = facts
        .iter()
        .filter(|f| f.predicate == "power_on_default" && f.object == "yes")
        .map(|f| f.subject.as_str())
        .filter(|s| s.starts_with('G') && *s != "G10")
        .collect();
    assert!(on.contains("G141") && on.contains("G148") && on.contains("G154"));
    let block: Vec<&str> = on.into_iter().collect();
    clean(&format!("{}\nM30\n", block.join(" ")));
}

/// Each group with two or more G codes in the facts is in rule 01, or another rule compares it,
/// or it is open and the decision file names it. A new group in the facts makes this fail.
#[test]
fn every_group_is_in_a_rule_or_open_in_the_decision_file() {
    let facts = facts();
    let mut groups: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for f in facts.iter().filter(|f| f.predicate == "in_modal_group") {
        if f.subject.starts_with('G') && f.subject[1..].parse::<u32>().is_ok() {
            groups.entry(&f.object).or_default().insert(&f.subject);
        }
    }
    groups.retain(|_, codes| codes.len() > 1);
    let spec = spec();
    let other = ["03", "10", "12", "91"];
    let open = ["04", "17", "20", "32", "77", "95", "112"];
    let mut placed: Vec<&str> = spec.rules[0].groups.iter().map(String::as_str).collect();
    placed.extend(other.iter().chain(&open));
    placed.sort_unstable();
    let mut want: Vec<&str> = groups.into_keys().collect();
    want.sort_unstable();
    assert_eq!(placed, want);
    let decision = read("docs/decisions/1611-okuma-osp-p300m.md");
    for g in open {
        assert!(decision.contains(&format!("| {g} |")), "group {g}");
    }
}

/// The open groups give no finding: the decision file has the reason for each.
#[test]
fn open_groups_give_no_finding() {
    for block in [
        "G31 G413 X10",
        "G92 G96 X0",
        "G101 G102",
        "G501 G580",
        "G165 G166",
        "G480 G481",
    ] {
        clean(&format!("{block}\nM30\n"));
    }
}
