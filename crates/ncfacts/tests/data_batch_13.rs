//! Batch 13 of the ncfacts export, CamCraftLabs#539 (docs/ncfacts-audit/batch-13.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds. A control that it only changes keeps its pin in its earlier test.
const WANT: [(&str, usize); 14] = [
    ("anilam-3300m", 470),
    ("anilam-5300m", 931),
    ("anilam-6000i", 1019),
    ("emco-emcotronic-tm02", 785),
    ("emco-f1-cnc", 259),
    ("emco-winnc-emcotronic-mc", 404),
    ("emco-winnc-fagor8055-mc", 330),
    ("emco-winnc-fagor8055-tc", 314),
    ("emco-winnc-fanuc31i-tb", 1964),
    ("emco-winnc-sinumerik-operate-tc", 1586),
    ("fanuc-16i-18i-ta", 621),
    ("fanuc-21i-ma", 1745),
    ("mazak-integrex-matrix", 561),
    ("weihong-ncstudio", 524),
];

/// Every control of the batch: the guards below run on all of them.
const CONTROLS: [&str; 15] = [
    "anilam-3300m",
    "anilam-5300m",
    "anilam-6000i",
    "emco-emcotronic-tm02",
    "emco-f1-cnc",
    "emco-winnc-emcotronic-mc",
    "emco-winnc-fagor8055-mc",
    "emco-winnc-fagor8055-tc",
    "emco-winnc-fanuc31i-tb",
    "emco-winnc-sinumerik-operate-tc",
    "fanuc-16i-18i-ta",
    "fanuc-21i-ma",
    "mazak-integrex-matrix",
    "prototrak",
    "weihong-ncstudio",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_13_counts_match_the_audit() {
    let set = load();
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 11513);
}

#[test]
fn batch_13_names_no_cam_or_probing_vendor() {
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
fn batch_13_has_no_alarm_numbers() {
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
