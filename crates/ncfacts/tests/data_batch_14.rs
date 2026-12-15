//! Batch 14 of the ncfacts export, CamCraftLabs#539 (docs/ncfacts-audit/batch-14.md).

use std::path::PathBuf;

use ncfacts::{Fact, FactSet};

#[path = "common/alarm.rs"]
mod alarm;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// Controls that this batch adds. A control that it only changes keeps its pin in its earlier test.
const WANT: [(&str, usize); 4] = [
    ("heidenhain-tnc310", 867),
    ("heidenhain-tnc320", 4476),
    ("heidenhain-tnc406", 630),
    ("heidenhain-tnc7-basic", 5234),
];

/// Every control of the batch: the guards below run on all of them.
const CONTROLS: [&str; 7] = [
    "brother-speedio",
    "heidenhain-tnc310",
    "heidenhain-tnc320",
    "heidenhain-tnc406",
    "heidenhain-tnc7-basic",
    "mazak-mazatrol-t",
    "okuma-osp-p300",
];

fn load() -> FactSet {
    FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn text(f: &Fact) -> String {
    let note = f.note.as_deref().unwrap_or("");
    format!("{} {} {} {note}", f.subject, f.qualifier, f.object)
}

#[test]
fn batch_14_counts_match_the_audit() {
    let set = load();
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 11207);
}

/// The first number of a system variable subject (`#3601~#3608` gives 3601).
fn variable(subject: &str) -> Option<u32> {
    let rest = subject.strip_prefix('#')?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// The result variables of the Brother automatic workpiece measurement stay out (audit section b).
#[test]
fn batch_14_has_no_brother_measurement_result_variables() {
    let set = load();
    let hits: Vec<_> = set
        .by_control("brother-speedio")
        .filter(|f| variable(&f.subject).is_some_and(|n| (3601..=3638).contains(&n)))
        .map(|f| f.subject.as_str())
        .collect();
    assert!(hits.is_empty(), "measurement result variables: {hits:?}");
}

/// The Mazak MES units stay out, with their M codes and parameters (audit section b). Two lines
/// about another subject name them: an END unit restriction and the table of unit ID codes.
#[test]
fn batch_14_has_no_mazak_measuring_unit() {
    let set = load();
    let named: Vec<_> = set
        .by_control("mazak-mazatrol-t")
        .filter(|f| {
            text(f)
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|w| w == "MES")
        })
        .map(|f| f.subject.as_str())
        .collect();
    assert_eq!(named, ["END unit SHIFT", "G425 I"]);
}

#[test]
fn batch_14_names_no_cam_or_probing_vendor() {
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

/// Lines of the changed controls that the alarm rule flags and that stay, as (control, subject,
/// page). The first two name no alarm number (a percentage, a protection level). The others are
/// carried lines of earlier batches, which follow the rule of their own batch.
const ALLOWED: [(&str, &str, u32); 7] = [
    ("brother-speedio", "corner shape error", 402),
    ("brother-speedio", "tapping sync error alarm", 235),
    ("brother-speedio", "#3000", 274),
    ("brother-speedio", "#3006", 274),
    (
        "brother-speedio",
        "Error detection when there is no intersection during inner diameter compensation",
        182,
    ),
    ("okuma-osp-p300", "G152", 355),
    ("okuma-osp-p300", "Y", 322),
];

#[test]
fn batch_14_has_no_alarm_numbers() {
    let set = load();
    let mut hits = Vec::new();
    for c in CONTROLS {
        if alarm::OPEN_DOC.contains(&c) {
            continue;
        }
        for f in set.by_control(c) {
            let allowed = ALLOWED.contains(&(c, f.subject.as_str(), f.pdf_page));
            if !allowed && alarm::names_alarm_number(&text(f)) {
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
