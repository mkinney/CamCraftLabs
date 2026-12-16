//! Batch 17 of the ncfacts export, CamCraftLabs#552 (docs/ncfacts-audit/batch-17.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
#[allow(dead_code)]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds, with their line counts.
const WANT: [(&str, usize); 10] = [
    ("fanuc-0id-lathe", 2027),
    ("fanuc-0id-mc", 1864),
    ("fanuc-0m", 445),
    ("fidia-classe-c", 929),
    ("makino-mgw", 1279),
    ("mazak-eia-iso-640m", 2025),
    ("mazak-mazatrol-m32", 194),
    ("romi-siemens-840d-mc", 599),
    ("selca-s4000", 2395),
    ("takamaz-x10i-21itb", 188),
];

/// Every control with lines: the guards below run on all of them.
const CONTROLS: [&str; 10] = [
    "fanuc-0id-lathe",
    "fanuc-0id-mc",
    "fanuc-0m",
    "fidia-classe-c",
    "makino-mgw",
    "mazak-eia-iso-640m",
    "mazak-mazatrol-m32",
    "romi-siemens-840d-mc",
    "selca-s4000",
    "takamaz-x10i-21itb",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_17_counts_match_the_audit() {
    let set = load();
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 11945);
}

#[test]
fn batch_17_has_no_alarm_numbers() {
    let set = load();
    let mut hits = Vec::new();
    for (c, _) in WANT {
        for f in set.by_control(c) {
            // Each field on its own: an object that ends in "alarm" before a note that starts
            // with a parameter value ("0 stops ...") names no alarm number.
            let note = f.note.as_deref().unwrap_or("");
            let fields = [&f.subject, &f.qualifier, &f.object, note];
            if fields.iter().any(|t| alarm::names_alarm_number(t)) {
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

/// The graph holds no fact of this control with `verified` = `yes` (audit section c).
#[test]
fn doosan_dnm5700_828d_exports_nothing() {
    assert_eq!(load().by_control("doosan-dnm5700-828d").count(), 0);
}

#[test]
fn batch_17_names_no_cam_or_probing_vendor() {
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

/// The number of a word such as `G75`, also in a longer subject such as `G75 R`.
fn g_number(subject: &str) -> Option<u32> {
    subject.split(' ').next()?.strip_prefix('G')?.parse().ok()
}

/// The number of a variable such as `#522`.
fn variable(subject: &str) -> Option<u32> {
    subject.split(' ').next()?.strip_prefix('#')?.parse().ok()
}

/// What the audit (section b) drops by subject: built-in measuring, touch-sensing and probe digitizing cycles.
fn measuring(control: &str, f: &Fact) -> bool {
    let g = g_number(&f.subject);
    match control {
        "fidia-classe-c" => {
            (243..=283).contains(&f.pdf_page)
                || g.is_some_and(|n| matches!(n, 59 | 73..=79 | 172 | 173 | 177 | 179))
                || f.subject.split(' ').next() == Some("M27")
                || f.qualifier.contains("C3")
        }
        "makino-mgw" => {
            g.is_some_and(|n| (75..=87).contains(&n))
                || variable(&f.subject)
                    .is_some_and(|n| (520..=528).contains(&n) || (550..=559).contains(&n))
        }
        "selca-s4000" => g.is_some_and(|n| matches!(n, 872 | 873 | 877 | 879..=891)),
        "takamaz-x10i-21itb" => f.subject == "M96",
        _ => false,
    }
}

#[test]
fn batch_17_has_no_measuring_cycle_facts() {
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

/// Codes next to the dropped ones that are control behaviour and stay.
#[test]
fn batch_17_keeps_the_plain_codes() {
    let set = load();
    for (c, subject) in [
        ("fanuc-0id-lathe", "G36"),
        ("mazak-eia-iso-640m", "G37"),
        ("makino-mgw", "G73"),
        ("romi-siemens-840d-mc", "M52"),
        ("selca-s4000", "G89"),
    ] {
        assert!(
            set.by_control(c).any(|f| f.subject == subject),
            "{c}: {subject} must stay"
        );
    }
}

/// A bare number that the manual documents as a parameter is not an alarm number, so it is exported.
#[test]
fn batch_17_exports_parameters_with_a_bare_number() {
    let set = load();
    for (c, subject) in [
        ("fanuc-0id-lathe", "5003"),
        ("fanuc-0id-mc", "1420"),
        ("fanuc-0m", "522"),
    ] {
        assert!(
            set.by_control(c).any(|f| f.subject == subject),
            "{c}: parameter {subject}"
        );
    }
}
