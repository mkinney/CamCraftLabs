//! Pinned counts for batch 6/7 of the full ncfacts export (docs/ncfacts-audit/batch-6.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 12] = [
    ("okuma-osp-e100l", 2296),
    ("okuma-osp-e100m", 2689),
    ("okuma-osp-p200l", 1926),
    ("okuma-osp-p200m", 2538),
    ("okuma-osp-p300", 1445),
    ("okuma-osp-u100l", 1109),
    ("okuma-osp5000l-g", 1279),
    ("okuma-osp5020m", 2427),
    ("planetcnc", 235),
    ("prototrak", 1085),
    ("richauto", 161),
    ("ruida-rdc6445g", 120),
];

#[test]
fn batch_6_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 17310);
}

#[test]
fn batch_6_names_no_cam_or_probing_vendor() {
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

#[test]
fn batch_6_has_no_dropped_gauging_subject_or_renishaw_control() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(set.by_control("renishaw-okuma").count(), 0);
    let prefixes = ["VXM", "VEX", "VIMD", "VCEJM", "VCNGC", "VMCN", "VTLNG"];
    let exact = ["VOK1", "VOK2", "VNUM", "VSPSB"];
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let s = f.subject.as_str();
            let hit = prefixes.iter().any(|p| s.starts_with(p)) || exact.contains(&s);
            assert!(!hit, "{c}: dropped gauging subject {s}");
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
fn batch_6_has_no_alarm_numbers() {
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
