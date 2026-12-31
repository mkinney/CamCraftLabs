//! Batch 19 of the ncfacts export, CamCraftLabs#1611 (docs/ncfacts-audit/batch-19.md):
//! `okuma-osp-p300m`, the Okuma OSP-P300 for machining centres, in full.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
#[allow(dead_code)]
mod alarm;

/// The control and its fact count, as the audit gives them.
const WANT: (&str, usize) = ("okuma-osp-p300m", 3078);

fn facts() -> Vec<Fact> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts");
    let set = FactSet::load_dir(&dir).unwrap_or_else(|e| panic!("{e}"));
    set.by_control(WANT.0).cloned().collect()
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_19_count_matches_the_audit() {
    assert_eq!(facts().len(), WANT.1);
}

/// A group has one spelling (`01`, not `1`), so a rule for the group finds all its codes.
#[test]
fn batch_19_group_numbers_have_two_digits() {
    for f in facts().iter().filter(|f| f.predicate == "in_modal_group") {
        assert!(f.object.len() >= 2, "{}: group {}", f.subject, f.object);
    }
}

/// The subjects to which the facts of one predicate give more than one value.
fn two_values(facts: &[Fact], predicate: &str) -> Vec<String> {
    let mut values: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for f in facts.iter().filter(|f| f.predicate == predicate) {
        values.entry(&f.subject).or_default().insert(&f.object);
    }
    values.retain(|_, v| v.len() > 1);
    values.into_keys().map(String::from).collect()
}

/// No claim is in the file twice, and no two facts say different things of one code, except
/// where the manual does so itself: the audit lists those points ("Contradictions").
#[test]
fn batch_19_says_one_thing_of_each_code() {
    let facts = facts();
    let mut seen = BTreeSet::new();
    for f in &facts {
        let key = (
            &f.subject,
            &f.qualifier,
            &f.predicate,
            &f.object,
            f.pdf_page,
        );
        assert!(seen.insert(key), "twice: {key:?}");
    }
    assert_eq!(two_values(&facts, "in_modal_group"), Vec::<String>::new());
    assert_eq!(two_values(&facts, "modal"), ["G62", "G71"]);
    assert_eq!(two_values(&facts, "power_on_default"), ["G17"]);
}

/// A modal code is valid until another code of its group comes (p. 61), so a group has one code
/// that is active at power-on. Group 91 has three, one for each of its functions: the audit
/// lists it ("Contradictions").
#[test]
fn batch_19_has_one_power_on_code_in_a_group() {
    let facts = facts();
    let on: BTreeSet<&str> = facts
        .iter()
        .filter(|f| f.predicate == "power_on_default" && f.object == "yes")
        .map(|f| f.subject.as_str())
        .collect();
    let mut groups: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for f in facts.iter().filter(|f| f.predicate == "in_modal_group") {
        if on.contains(f.subject.as_str()) {
            groups.entry(&f.object).or_default().insert(&f.subject);
        }
    }
    groups.retain(|_, codes| codes.len() > 1);
    let want = BTreeSet::from(["G141", "G148", "G154"]);
    assert_eq!(groups, BTreeMap::from([("91", want)]));
}

/// Only the programming manual is exported; the two alarm lists are held, and no exported
/// fact names an alarm number (the five VDOUT user-alarm facts keep the class letter only).
#[test]
fn batch_19_has_no_alarm_list() {
    for f in facts() {
        assert!(f.source.contains("ME33-022-R7"), "{}", f.source);
        assert_ne!(f.predicate, "alarm_if", "{} p{}", f.subject, f.pdf_page);
        let t = text(&f);
        assert!(!alarm::names_alarm_number(&t), "{t}");
    }
}

/// The clean-room rule of AGENTS.md: no fact names a CAM or probing vendor.
#[test]
fn batch_19_names_no_cam_or_probing_vendor() {
    let banned = ["autodesk", "fusion 360", "hsmworks", "renishaw", "wips"];
    for f in facts() {
        let lowered = text(&f).to_lowercase();
        for b in banned {
            assert!(!lowered.contains(b), "{}: names {b}", f.subject);
        }
    }
}

/// The batch-6 Okuma rule: the gauging judgement/number variables written for
/// measured-result printout, and the spec code of the OEM measuring maker-subprogram
/// packages, stay out (audit section b).
#[test]
fn batch_19_has_no_gauging_variable_facts() {
    let gauging = ["VOK1", "VOK2", "VNUM", "VSPSB"];
    for f in facts() {
        let first = f.subject.split(' ').next().unwrap_or("");
        assert!(!gauging.contains(&first), "{} p{}", f.subject, f.pdf_page);
    }
}
