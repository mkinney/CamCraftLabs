//! Pinned counts for batch 9/11 of the full ncfacts export (docs/ncfacts-audit/batch-9.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 14] = [
    ("doosan-puma-tt-31i", 596),
    ("dynapath-delta", 1084),
    ("emco-winnc-sinumerik-operate-mc", 569),
    ("emco-winnc-sinumerik810-tc", 205),
    ("fadal-cnc88", 1786),
    ("fanuc-0i-ma", 815),
    ("fanuc-15i-mb", 1525),
    ("fanuc-16i-18i-mb", 3032),
    ("fanuc-16i-18i-tb", 1735),
    ("fanuc-20-ta", 469),
    ("fanuc-21i-mb", 1758),
    ("fluidnc", 136),
    ("heidenhain-millplus", 2142),
    ("heidenhain-tnc128", 947),
];

#[test]
fn batch_9_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 16799);
}

#[test]
fn batch_9_names_no_cam_or_probing_vendor() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let banned = ["autodesk", "fusion 360", "hsmworks", "renishaw", "wips"];
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let note = f.note.as_deref().unwrap_or("");
            let text = format!("{} {} {} {note}", f.subject, f.qualifier, f.object).to_lowercase();
            for b in banned {
                assert!(!text.contains(b), "{c} {}: names {b}", f.subject);
            }
        }
    }
}

/// An alarm number: a 3 or 4 digit word right after the word "alarm", with an optional
/// level letter between them (`Alarm B 2242`, `alarm 2258`).
fn names_alarm_number(text: &str) -> bool {
    let words: Vec<String> = text
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| "(),.;:".contains(c)))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let digits = |w: &String| {
        let first = w.split('-').next().unwrap_or("");
        (3..=4).contains(&first.len()) && first.bytes().all(|b| b.is_ascii_digit())
    };
    let level = |w: &String| matches!(w.as_str(), "a" | "b" | "c" | "d");
    words.iter().enumerate().any(|(i, w)| {
        (w == "alarm" || w == "alarms")
            && words
                .get(i + 1)
                .is_some_and(|n| digits(n) || (level(n) && words.get(i + 2).is_some_and(digits)))
    })
}

#[test]
fn batch_9_has_no_alarm_numbers() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let note = f.note.clone().unwrap_or_default();
            for (field, text) in [
                ("subject", &f.subject),
                ("object", &f.object),
                ("note", &note),
            ] {
                assert!(
                    !names_alarm_number(text),
                    "{c} {}: alarm number in {field}",
                    f.subject
                );
            }
            let s = f.subject.as_str();
            let lead = s.bytes().take_while(u8::is_ascii_digit).count();
            let numbered = (3..=4).contains(&lead) && s.as_bytes().get(lead) == Some(&b' ');
            assert!(!numbered, "{c}: subject starts with an alarm number: {s}");
        }
    }
}
