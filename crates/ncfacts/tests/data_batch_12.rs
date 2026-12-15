//! Batch 12 of the ncfacts export, CamCraftLabs#539 (docs/ncfacts-audit/batch-12.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds. A control that it only changes keeps its pin in its earlier test.
const WANT: [(&str, usize); 2] = [("agie-agievision", 857), ("flow-flowcut", 86)];

/// The changed controls that are not open-doc and got new lines, with the number of their lines that
/// the shared alarm-number rule hits. All of those lines are carried from earlier batches, so a new
/// line that names an alarm number raises the count.
const CARRIED_ALARM_LINES: [(&str, usize); 7] = [
    ("fagor-8055m", 0),
    ("fagor-8055t", 1),
    ("fanuc-macro-b", 1),
    ("haas-ngc-mill", 4),
    ("mitsubishi-m800", 217),
    ("sinumerik-802d-turn", 10),
    ("syntec-mill", 1),
];

/// AGIE multi-touch centring and alignment actions: measuring cycles, dropped by the clean room.
const AGIE_MEASURING: [&str; 8] = [
    "8040", "8043", "8045", "8046", "8048", "8051", "8052", "8083",
];

/// Every control of the batch: the guards below run on all of them.
const CONTROLS: [&str; 15] = [
    "agie-agievision",
    "flow-flowcut",
    "fagor-8055m",
    "fagor-8055t",
    "fanuc-macro-b",
    "grbl",
    "grblhal",
    "haas-ngc-mill",
    "heidenhain-tnc640",
    "linuxcnc",
    "mach4",
    "mitsubishi-m800",
    "sinumerik-802d-turn",
    "syntec-mill",
    "tinyg",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_12_counts_match_the_audit() {
    let set = load();
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 943);
}

/// The dropped action code that a subject or qualifier names, if any. The code is a whole token:
/// `8051`, an event form such as `AEIA+8051`, or the first word of a qualifier such as `8043 bath`.
fn measuring_code<'a>(subject: &'a str, qualifier: &'a str) -> Option<&'a str> {
    subject
        .split(|c: char| !c.is_ascii_alphanumeric())
        .chain(qualifier.split(|c: char| !c.is_ascii_alphanumeric()))
        .find(|t| AGIE_MEASURING.contains(t))
}

#[test]
fn measuring_code_reads_the_subject_and_the_qualifier() {
    assert_eq!(measuring_code("8051", ""), Some("8051"));
    assert_eq!(measuring_code("AEIA+8051", ""), Some("8051"));
    // The form of the batch 12 review: the code is in the qualifier, not in the subject.
    assert_eq!(measuring_code("AEFA", "8043 bath"), Some("8043"));
    assert_eq!(measuring_code("AEFA", "8043 precision"), Some("8043"));
    // Kept actions, and a code that is only part of a longer number, are not hits.
    assert_eq!(measuring_code("AEFA+8042", ""), None);
    assert_eq!(measuring_code("AEFA", "8000 type"), None);
    assert_eq!(measuring_code("AEFA", "80430 bath"), None);
}

#[test]
fn batch_12_drops_the_agie_measuring_actions() {
    let set = load();
    for f in set.by_control("agie-agievision") {
        if let Some(code) = measuring_code(&f.subject, &f.qualifier) {
            panic!(
                "{} / {} p{}: measuring action {code}",
                f.subject, f.qualifier, f.pdf_page
            );
        }
    }
}

/// Mitsubishi touch-probe parameters of the built-in measuring cycle: dropped as a cycle.
/// `#8711` and `#8712` (TLM measuring axis) are not here: they belong to automatic TLM and stay.
const MITSUBISHI_MEASURING: [&str; 6] = ["#8701", "#8702", "#8703", "#8704", "#8705", "#8706"];

#[test]
fn batch_12_drops_the_mitsubishi_touch_probe_parameters_and_keeps_tlm_axes() {
    let set = load();
    for f in set.by_control("mitsubishi-m800") {
        let first = f.subject.split_whitespace().next().unwrap_or("");
        assert!(
            !MITSUBISHI_MEASURING.contains(&first),
            "{} p{}: tool measuring cycle parameter",
            f.subject,
            f.pdf_page
        );
    }
    for want in ["#8711", "#8712"] {
        assert!(
            set.by_control("mitsubishi-m800")
                .any(|f| f.subject.split_whitespace().next() == Some(want)),
            "{want}: TLM axis line must stay"
        );
    }
}

#[test]
fn batch_12_adds_no_alarm_numbers_to_changed_controls() {
    let set = load();
    for (c, carried) in CARRIED_ALARM_LINES {
        let hits = set
            .by_control(c)
            .filter(|f| alarm::names_alarm_number(&text(f)))
            .count();
        assert_eq!(hits, carried, "{c}: lines that name an alarm number");
    }
}

#[test]
fn batch_12_names_no_cam_or_probing_vendor() {
    let set = load();
    let banned = ["autodesk", "fusion 360", "hsmworks", "renishaw", "wips"];
    for c in CONTROLS {
        for f in set.by_control(c) {
            let text = text(f).to_lowercase();
            for b in banned {
                assert!(!text.contains(b), "{c} {}: names {b}", f.subject);
            }
        }
    }
}

#[test]
fn batch_12_has_no_alarm_numbers() {
    let set = load();
    let mut hits = Vec::new();
    // The added controls: the changed ones are counted in the test below.
    for (c, _) in WANT {
        if alarm::OPEN_DOC.contains(&c) {
            continue;
        }
        for f in set.by_control(c) {
            if alarm::names_alarm_number(&text(f)) {
                hits.push(format!("{c} {} p{}", f.subject, f.pdf_page));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "{} facts name an alarm number: {hits:?}",
        hits.len()
    );
}
