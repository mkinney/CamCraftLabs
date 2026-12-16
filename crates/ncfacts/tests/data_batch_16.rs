//! Batch 16 of the ncfacts export, CamCraftLabs#552 (docs/ncfacts-audit/batch-16.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
#[allow(dead_code)]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds, with their line counts.
const WANT: [(&str, usize); 12] = [
    ("adtech-cnc4340", 403),
    ("daewoo-fanuc-mc", 278),
    ("denford-lathe", 138),
    ("doosan-ezguide-i-mc", 84),
    ("doosan-fanuc-30-lathe", 711),
    ("emag-fanuc-lathe", 355),
    ("emco-emcotronic-m1", 628),
    ("emco-winnc-sinumerik810-mc", 541),
    ("emco-winnc-sinumerik840d-mc", 1279),
    ("emco-winnc-sinumerik840d-tc", 1112),
    ("emco-winnc-tnc426-mc", 1106),
    ("fanuc-0i-m", 266),
];

/// Every control with lines: the guards below run on all of them.
const CONTROLS: [&str; 12] = [
    "adtech-cnc4340",
    "daewoo-fanuc-mc",
    "denford-lathe",
    "doosan-ezguide-i-mc",
    "doosan-fanuc-30-lathe",
    "emag-fanuc-lathe",
    "emco-emcotronic-m1",
    "emco-winnc-sinumerik810-mc",
    "emco-winnc-sinumerik840d-mc",
    "emco-winnc-sinumerik840d-tc",
    "emco-winnc-tnc426-mc",
    "fanuc-0i-m",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_16_counts_match_the_audit() {
    let set = load();
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 6901);
}

#[test]
fn batch_16_has_no_alarm_numbers() {
    let set = load();
    let mut hits = Vec::new();
    for (c, _) in WANT {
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

#[test]
fn batch_16_names_no_cam_or_probing_vendor() {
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
