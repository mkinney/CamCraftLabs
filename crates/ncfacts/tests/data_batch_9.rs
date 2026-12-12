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
    ("fadal-cnc88", 1736),
    ("fanuc-0i-ma", 815),
    ("fanuc-15i-mb", 1525),
    ("fanuc-16i-18i-mb", 3023),
    ("fanuc-16i-18i-tb", 1735),
    ("fanuc-20-ta", 469),
    ("fanuc-21i-mb", 1694),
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
    assert_eq!(total, 16676);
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

/// Controls with public documentation: their alarm facts stay in `data/` (audit section e).
const OPEN_DOC: [&str; 1] = ["fluidnc"];

/// Letter codes that FANUC puts before an alarm number (`PS0271`, `SV 417`).
const CODED: [&str; 10] = ["ps", "sr", "ex", "sv", "ot", "bg", "io", "ds", "oh", "sp"];

/// Words that can stand between "alarm" or "error" and its number (`P/S alarm No. 10`).
const FILL: [&str; 11] = [
    "ps", "no", "nos", "number", "numbers", "code", "codes", "a", "b", "c", "d",
];

/// True if the text names an error number with a letter prefix: after "alarm", "error", "fault" or
/// "message" (`error P77`, `alarm No. E12`), or a P number after a verb (`unlisted G-codes cause P77`).
/// G and M words are program words, and a P word in another clause is a parameter.
fn names_prefixed_error(text: &str) -> bool {
    let text = text.to_lowercase().replace("no. ", "no ");
    let number = |w: &str| {
        let n = w.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let digits = (2..=3).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| w[..w.len() - n.len()].to_string())
    };
    text.split([';', ',', '.']).any(|clause| {
        let words: Vec<&str> = clause
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        words.iter().enumerate().any(|(i, w)| {
            let rest = &words[i + 1..];
            let named = ["alarm", "error", "fault", "message"].contains(&w.trim_end_matches('s'))
                && rest
                    .iter()
                    .find(|n| !FILL.contains(*n))
                    .and_then(|n| number(n))
                    .is_some_and(|p| (1..=3).contains(&p.len()) && p != "g" && p != "m");
            let verb = ["caus", "trigger", "rais"].iter().any(|v| {
                w.strip_prefix(v)
                    .is_some_and(|end| ["", "e", "es", "ed", "ing", "s"].contains(&end))
            });
            let caused = verb && rest.first().and_then(|n| number(n)).as_deref() == Some("p");
            named || caused
        })
    })
}

/// True if the text names an alarm or error number: "alarm" or "error" and then a number
/// (`Alarm 61183`, `error-1002`, `alarm P/S 186`), or a letter code with one (`P/S 034`, `PS34`).
fn names_alarm_number(text: &str) -> bool {
    if names_prefixed_error(text) {
        return true;
    }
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
                .is_some_and(|n| digits(n, 1, 6));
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
        "P/S alarm 41",
        "alarm-181",
        "error-1002",
        "causes alarm PS0271",
        "causes alarm PS34.",
        "alarm P/S 186",
        "alarm P/S5196",
        "(alarm PS/0175)",
        "raises P/S 0178 or 5013",
        "P/S alarm No. 10",
        "P/S alarm No.003",
        "triggers Alarm 61183.",
        "P/S alarm 67",
        "alarm SV 417",
        "overheat alarm SP0242",
        "axis controller error 3",
        "Alarm B 2242",
        "others trigger error P77.",
        "unlisted G-codes cause P77.",
        "may cause P117 during automatic replacement",
        "triggers fault (error P01)",
        "error No. P341",
        "alarm E12",
        "Fault P306 raised",
        "triggers message P04",
    ] {
        assert!(names_alarm_number(text), "missed: {text}");
    }
    for text in [
        "raises an alarm",
        "triggers a P/S alarm",
        "displayed alarm number is 3000 plus the assigned value",
        "alarm occurs if M03/M04 commanded without M66/M67",
        "errors near 180 degrees",
        "SPM",
        "switching it on raises an error; P90 sets the limit",
        "causes G04 to count revolutions",
        "triggers M06",
        "alarm G20",
        "error if R1 equals tool radius",
        "even when P4913 suppresses fluctuation alarms",
        "alarm parameter P10",
        "errors during RS-232 input",
    ] {
        assert!(!names_alarm_number(text), "false hit: {text}");
    }
}

#[test]
fn batch_9_has_no_alarm_numbers() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut bad = Vec::new();
    for (c, _) in WANT.iter().filter(|(c, _)| !OPEN_DOC.contains(c)) {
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

/// Only one program alarm cancels EGB synchronization (GFZ-63534EN/02, PDF pages 578, 593 and
/// 597). With its number removed, the text must still say which one, not "a program alarm".
#[test]
fn egb_sync_is_canceled_by_one_named_program_alarm_only() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut pages = Vec::new();
    for f in set.by_control("fanuc-16i-18i-mb") {
        if f.subject != "G81" || !matches!(f.qualifier.as_str(), "EGB" | "hobbing") {
            continue;
        }
        let named = "alarm that asks for a power-off after a parameter change";
        for text in [f.object.as_str(), f.note.as_deref().unwrap_or("")] {
            let rest = text.replace(named, "").to_lowercase();
            for broad in ["a program alarm", "any program alarm", "p/s"] {
                assert!(!rest.contains(broad), "any program alarm: {text}");
            }
        }
        if f.object.contains(named) {
            pages.push(f.pdf_page);
        }
    }
    pages.sort_unstable();
    assert_eq!(pages, [578, 593, 597]);
}

/// The printed text of a Fadal message: two or more words in capitals, or a first word "ERROR".
fn is_message_text(subject: &str) -> bool {
    let words: Vec<&str> = subject
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    let capitals = |w: &&&str| w.len() >= 3 && w.bytes().all(|b| b.is_ascii_uppercase());
    words.iter().filter(capitals).count() >= 2 || words.first() == Some(&"ERROR")
}

#[test]
fn batch_9_has_no_fadal_message_list() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let section: Vec<_> = set
        .by_control("fadal-cnc88")
        .filter(|f| f.source.contains("Section 10: Error Messages"))
        .collect();
    assert!(!section.is_empty(), "Section 10 has behaviour facts");
    for f in section {
        assert!(!is_message_text(&f.subject), "message text: {}", f.subject);
    }
}
