//! Batch 18 of the ncfacts export, CamCraftLabs#552 (docs/ncfacts-audit/batch-18.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
#[allow(dead_code)]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch changes; their counts are pinned in the test of an earlier batch. The number is
/// the count of carried lines that name an alarm number: a new line must not add one.
const CARRIED_ALARM_LINES: [(&str, usize); 8] = [
    ("heidenhain-tnc7", 2),
    ("hurco-winmax", 2),
    ("mitsubishi-m800", 217),
    ("mitsubishi-m800-lathe", 65),
    ("richauto", 0),
    ("sinumerik-828d-mill", 0),
    ("sinumerik-one", 4),
    ("yasnac-lx3", 1),
];

/// Every control with lines: the guards below run on all of them.
const CONTROLS: [&str; 8] = [
    "heidenhain-tnc7",
    "hurco-winmax",
    "mitsubishi-m800",
    "mitsubishi-m800-lathe",
    "richauto",
    "sinumerik-828d-mill",
    "sinumerik-one",
    "yasnac-lx3",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_18_names_no_cam_or_probing_vendor() {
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
fn batch_18_adds_no_alarm_numbers_to_changed_controls() {
    let set = load();
    for (c, carried) in CARRIED_ALARM_LINES {
        let hits = set
            .by_control(c)
            .filter(|f| alarm::names_alarm_number(&text(f)))
            .count();
        assert_eq!(hits, carried, "{c}: lines that name an alarm number");
    }
}

/// Measuring-cycle manuals and probing programs that the audit (section b) drops.
fn measuring(control: &str, f: &Fact) -> bool {
    let first = f.subject.split(' ').next().unwrap_or("");
    let variable = first.strip_prefix('#').and_then(|n| n.parse::<u32>().ok());
    match control {
        "heidenhain-tnc7" => {
            let cycle = f
                .subject
                .strip_prefix("Cycle ")
                .and_then(|s| s.split(' ').next());
            f.source.contains("Measuring Cycles")
                || cycle.and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| {
                    matches!(n, 1 | 3 | 4) || (400..=499).contains(&n) || (1400..=1499).contains(&n)
                })
        }
        "hurco-winmax" => {
            ["P1000", "P2000", "P3000", "P4000", "P5000", "P6000", "G165"].contains(&first)
                || variable
                    .is_some_and(|n| (3102..=3104).contains(&n) || (3110..=3129).contains(&n))
        }
        _ => false,
    }
}

#[test]
fn batch_18_has_no_measuring_cycle_facts() {
    let set = load();
    for c in CONTROLS {
        for f in set.by_control(c) {
            assert!(
                !measuring(c, f),
                "{c} {} p{}: measuring cycle",
                f.subject,
                f.pdf_page
            );
        }
    }
}

/// The new manuals that this batch brings into the data of the changed controls.
#[test]
fn batch_18_adds_facts_of_the_new_manuals() {
    let set = load();
    for (c, title) in [
        ("heidenhain-tnc7", "Machining Cycles"),
        ("hurco-winmax", "704-0116-310"),
        ("mitsubishi-m800", "IB-1501277"),
        ("mitsubishi-m800-lathe", "IB-1501619"),
        ("richauto", "B11"),
        ("richauto", "F141"),
        ("yasnac-lx3", "TOE-C843-9.21E"),
    ] {
        assert!(
            set.by_control(c).any(|f| f.source.contains(title)),
            "{c}: no fact from {title}"
        );
    }
}
