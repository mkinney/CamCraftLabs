//! Pinned counts for batch 8/11 of the full ncfacts export (docs/ncfacts-audit/batch-8.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 14] = [
    ("allen-bradley-9series", 3076),
    ("anilam-3000m", 923),
    ("anilam-4200t", 629),
    ("anilam-5000m", 1090),
    ("anilam-6000m", 973),
    ("beckhoff-twincat-cnc", 2315),
    ("bosch-cc100m", 820),
    ("brother-tc31a", 1757),
    ("brother-tc32b", 620),
    ("cincinnati-acramatic-2100e", 240),
    ("deckel-dialog-2101", 48),
    ("doosan-ezguide-i-lathe", 38),
    ("doosan-puma-lathe", 341),
    ("doosan-puma-mx-tt", 723),
];

#[test]
fn batch_8_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 13593);
}

#[test]
fn batch_8_names_no_cam_or_probing_vendor() {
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

/// Letter codes that FANUC puts before an alarm number (`PS0271`, `SV 417`).
const CODED: [&str; 10] = ["ps", "sr", "ex", "sv", "ot", "bg", "io", "ds", "oh", "sp"];

/// Words that can stand between "alarm" or "error" and its number (`P/S alarm No. 10`).
const FILL: [&str; 11] = [
    "ps", "no", "nos", "number", "numbers", "code", "codes", "a", "b", "c", "d",
];

/// True if the text names an alarm or error number: "alarm" or "error" and then a number
/// (`Alarm 61183`, `error-1002`, `alarm P/S 186`), or a letter code with one (`P/S 034`, `PS34`).
fn names_alarm_number(text: &str) -> bool {
    let text = text.to_lowercase().replace('/', "");
    let words: Vec<&str> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let digits = |w: &str, lo: usize, hi: usize| {
        (lo..=hi).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_digit())
    };
    words.iter().enumerate().any(|(i, w)| {
        let rest = &words[i + 1..];
        let named = matches!(*w, "alarm" | "alarms" | "error" | "errors")
            && rest
                .iter()
                .find(|n| !FILL.contains(*n))
                .is_some_and(|n| digits(n, 3, 6));
        let split = CODED.contains(w) && rest.first().is_some_and(|n| digits(n, 2, 4));
        let joined = CODED
            .iter()
            .any(|c| w.strip_prefix(c).is_some_and(|n| digits(n, 2, 4)));
        named || split || joined
    })
}

#[test]
fn alarm_number_rule_finds_each_form() {
    for text in [
        "P/S 000",
        "P/S 37",
        "alarm-181",
        "error-1002",
        "causes alarm PS0271",
        "causes alarm PS34.",
        "alarm P/S 186",
        "alarm P/S5196",
        "(alarm PS/0175)",
        "raises P/S 0178 or 5013",
        "P/S alarm No.003",
        "triggers Alarm 61183.",
        "alarm SV 417",
        "overheat alarm SP0242",
        "unread value triggers error 20394.",
        "triggers alarm 9000+n",
        "fixed alarm number 9300",
        "Alarm B 2242",
    ] {
        assert!(names_alarm_number(text), "missed: {text}");
    }
    for text in [
        "raises an alarm",
        "triggers a P/S alarm",
        "displayed alarm number is 3000 plus the assigned value",
        "alarm occurs if M03/M04 commanded without M66/M67",
        "errors near 180 degrees",
        "0 = no error, 1 = error when the run ends",
        "(2) chord error, (3) acceleration",
        "two digits for error number (01-88)",
        "raises an alarm whose number is 9000 plus n",
        "SPM",
    ] {
        assert!(!names_alarm_number(text), "false hit: {text}");
    }
}

#[test]
fn batch_8_has_no_alarm_numbers() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut bad = Vec::new();
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let note = f.note.as_deref().unwrap_or("");
            for (field, text) in [
                ("subject", f.subject.as_str()),
                ("qualifier", f.qualifier.as_str()),
                ("object", f.object.as_str()),
                ("note", note),
            ] {
                if names_alarm_number(text) {
                    bad.push(format!("{c} {}: alarm number in {field}", f.subject));
                }
            }
            let s = f.subject.as_str();
            let lead = s.bytes().take_while(u8::is_ascii_digit).count();
            if (3..=4).contains(&lead) && s.as_bytes().get(lead) == Some(&b' ') {
                bad.push(format!("{c}: subject starts with an alarm number: {s}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} facts:\n{}", bad.len(), bad.join("\n"));
}

/// A row of an error table: the subject is an error group (`A14 00`, `A14 01`, `A14D2` of the
/// Bosch CC 100 M) or the text gives the meaning of one "error data" value.
fn is_error_table_row(subject: &str, text: &str) -> bool {
    let group: Vec<u8> = subject.bytes().filter(|b| *b != b' ').collect();
    let coded = group.len() == 5
        && group[0] == b'A'
        && group[1..3].iter().all(u8::is_ascii_digit)
        && (group[3] == b'D' || group[3].is_ascii_digit())
        && group[4].is_ascii_digit();
    let text = text.to_lowercase();
    let mut values = text.split("error data ").skip(1);
    coded || values.any(|t| t.starts_with(|c: char| c.is_ascii_digit()))
}

#[test]
fn error_table_rule_finds_each_form() {
    for s in ["A14 00", "A14 01", "A14D2"] {
        assert!(is_error_table_row(s, ""), "missed: {s}");
    }
    assert!(is_error_table_row("x", "Error data 10 in a group"));
    for s in ["A", "A14", "G75", "error messages"] {
        assert!(!is_error_table_row(s, "shows an error"), "false hit: {s}");
    }
}

#[test]
fn batch_8_has_no_error_tables() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut bad = Vec::new();
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let note = f.note.as_deref().unwrap_or("");
            let text = format!("{} {} {note}", f.qualifier, f.object);
            if is_error_table_row(&f.subject, &text) {
                bad.push(format!("{c} {} {}", f.subject, f.qualifier));
            }
        }
    }
    assert!(bad.is_empty(), "{} facts:\n{}", bad.len(), bad.join("\n"));
}
