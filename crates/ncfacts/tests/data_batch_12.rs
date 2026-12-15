//! Batch 12 of the ncfacts export, CamCraftLabs#539 (docs/ncfacts-audit/batch-12.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds. A control that it only changes keeps its pin in its earlier test.
const WANT: [(&str, usize); 2] = [("agie-agievision", 859), ("flow-flowcut", 86)];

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
const AGIE_MEASURING: [&str; 7] = ["8040", "8045", "8046", "8048", "8051", "8052", "8083"];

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
    assert_eq!(total, 945);
}

#[test]
fn batch_12_drops_the_agie_measuring_actions() {
    let set = load();
    for f in set.by_control("agie-agievision") {
        // `8051` or an event form such as `AEIA+8051`.
        let code = f.subject.rsplit('+').next().unwrap_or("");
        assert!(
            !AGIE_MEASURING.contains(&code),
            "{} p{}: measuring action",
            f.subject,
            f.pdf_page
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
