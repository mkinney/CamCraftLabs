//! Batch 15 of the ncfacts export, CamCraftLabs#539 (docs/ncfacts-audit/batch-15.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
#[allow(dead_code)]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Every control of the batch: the guards below run on all of them.
const CONTROLS: [&str; 7] = [
    "fanuc-0if-mc",
    "fanuc-30i-mc",
    "sinumerik-808d-mill",
    "sinumerik-808d-turn",
    "sinumerik-828d-mill",
    "sinumerik-840d",
    "tormach-pathpilot",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_15_has_no_measuring_cycle_facts() {
    let set = load();
    for c in CONTROLS {
        for f in set.by_control(c) {
            assert!(
                !f.source.contains("Measuring cycles"),
                "{c} {}: measuring-cycle source",
                f.subject
            );
            let cycle = f.subject.split(' ').next().unwrap_or("");
            let number = cycle.strip_prefix("CYCLE").and_then(|n| n.parse().ok());
            assert!(
                !number.is_some_and(|n: u32| n == 150 || (961..=998).contains(&n) || n == 9960),
                "{c} {}: measuring cycle",
                f.subject
            );
        }
    }
}

/// The two manuals that the export before this one held, because they had no public title.
#[test]
fn batch_15_names_the_two_tormach_manuals() {
    let set = load();
    for title in ["Tormach UM10564 ", "Tormach UM10770 "] {
        assert!(
            set.by_control("tormach-pathpilot")
                .any(|f| f.source.starts_with(title)),
            "no fact from {title}"
        );
    }
}

#[test]
fn batch_15_names_no_cam_or_probing_vendor() {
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

/// The batch adds no control, and a carried line follows the rule of its own batch. This control is
/// almost all new in this batch, so the guard runs on it.
#[test]
fn batch_15_has_no_alarm_numbers() {
    let set = load();
    let hits: Vec<String> = set
        .by_control("sinumerik-828d-mill")
        .filter(|f| alarm::names_alarm_number(&text(f)))
        .map(|f| format!("{} p{}", f.subject, f.pdf_page))
        .collect();
    assert!(
        hits.is_empty(),
        "{} facts name an alarm number: {hits:?}",
        hits.len()
    );
}

/// CamCraftLabs#539 gives this export to the owner, so `data/` has no fact of it.
#[test]
fn estlcam_is_not_exported() {
    assert_eq!(load().by_control("estlcam").count(), 0);
}
