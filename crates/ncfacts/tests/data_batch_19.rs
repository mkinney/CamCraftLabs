//! Batch 19 of the ncfacts export, CamCraftLabs#1611 (docs/ncfacts-audit/batch-19.md):
//! the first part of `okuma-osp-p300m`, the Okuma OSP-P300 for machining centres.

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
#[allow(dead_code)]
mod alarm;

/// The control and its fact count, as the audit gives them.
const WANT: (&str, usize) = ("okuma-osp-p300m", 189);

fn facts() -> Vec<Fact> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts");
    let set = FactSet::load_dir(&dir).unwrap_or_else(|e| panic!("{e}"));
    set.by_control(WANT.0).cloned().collect()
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

/// Only the programming manual is exported; the two alarm lists are held.
#[test]
fn batch_19_has_no_alarm_list() {
    for f in facts() {
        assert!(f.source.contains("ME33-022-R7"), "{}", f.source);
        assert_ne!(f.predicate, "alarm_if", "{} p{}", f.subject, f.pdf_page);
        let note = f.note.as_deref().unwrap_or("");
        let text = format!("{} {} {} {note}", f.subject, f.qualifier, f.object);
        assert!(!alarm::names_alarm_number(&text), "{text}");
    }
}

/// The audit's rule is no run of 8 words of the manual. Each text field of this part has
/// fewer than 8 words, so it cannot hold one.
#[test]
fn batch_19_text_fields_are_under_eight_words() {
    for f in facts() {
        for text in [&f.object, f.note.as_ref().unwrap_or(&f.object)] {
            let words = text
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|w| !w.is_empty())
                .count();
            assert!(words < 8, "{} p{}: {text}", f.subject, f.pdf_page);
        }
    }
}
