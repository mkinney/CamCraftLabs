//! Batch 12 of the ncfacts export, CamCraftLabs#539 (docs/ncfacts-audit/batch-12.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds. A control that it only changes keeps its pin in its earlier test.
const WANT: [(&str, usize); 2] = [("agie-agievision", 804), ("flow-flowcut", 86)];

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
    assert_eq!(total, 890);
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
    // Only the added controls: a carried line of a changed control follows the rule of its own batch.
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
