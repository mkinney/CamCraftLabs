//! Batch 19 of the ncfacts export, CamCraftLabs#1611 (docs/ncfacts-audit/batch-19.md):
//! `okuma-osp-p300m`, the Okuma OSP-P300 for machining centres, in full.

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
