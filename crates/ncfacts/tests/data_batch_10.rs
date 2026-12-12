//! Pinned counts for batch 10/11 of the full ncfacts export (docs/ncfacts-audit/batch-10.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 14] = [
    ("heidenhain-tnc135", 123),
    ("heidenhain-tnc415", 809),
    ("huazhong-hnc21m", 110),
    ("knd-k100ti", 518),
    ("kse-pca", 358),
    ("lnc-mill", 1028),
    ("matcam-waterjet", 121),
    ("mazak-preview-laser", 493),
    ("mazak-smoothg-lathe", 2278),
    ("mazak-smoothx", 2023),
    ("milltronics-centurion7", 958),
    ("mitsubishi-m700v-lathe", 267),
    ("mitsubishi-m700v-mc", 3723),
    ("num-1060m", 2264),
];

#[test]
fn batch_10_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 15073);
}

#[test]
fn batch_10_names_no_cam_or_probing_vendor() {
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

/// Words that can stand between "alarm" or "error" and its number (`P/S alarm No. 10`,
/// `alarm INT 3111`, `error message 101`).
const FILL: [&str; 17] = [
    "ps", "int", "no", "nos", "number", "numbers", "code", "codes", "message", "messages",
    "category", "series", "with", "a", "b", "c", "d",
];

/// `P` plus 2 or 3 digits is a program error on the Mitsubishi controls, except in the facts
/// on these subjects, where `P` is a word of the block (`G54.1 P48`, `M98 P100`).
const P_IS_A_WORD: [(&str, &str); 4] = [
    ("G10", "L20"),
    ("G10 L20", ""),
    ("G10 P", ""),
    ("M98 P", ""),
];

fn digits(word: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_digit())
}

/// A Mitsubishi error code: program error `P34`, operation error `O170`, `E98` or `Y51`.
fn is_error_code(word: &str) -> bool {
    ["p", "o", "e", "y"]
        .iter()
        .any(|l| word.strip_prefix(l).is_some_and(|n| digits(n, 2, 3)))
}

/// Lower-case words. `;` becomes a word, so that a number in the next clause is not matched.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('/', "")
        .replace(';', " stop ")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// True if the text names an alarm or error number: "alarm" or "error" and then a number or
/// a code (`alarm 08`, `error P45`), a code before the word (`P460 error`), `P/S 067`, or a
/// 3 or 4 digit number directly after "trigger", "raise" or "cause" (`can trigger 807`).
fn names_alarm_number(text: &str) -> bool {
    let words = words(text);
    words.iter().enumerate().any(|(i, w)| {
        let rest = &words[i + 1..];
        let after = rest.iter().find(|n| !FILL.contains(&n.as_str()));
        let alarm = matches!(w.as_str(), "alarm" | "alarms" | "error" | "errors");
        let before = i > 0 && is_error_code(&words[i - 1]);
        let named = alarm && (before || after.is_some_and(|n| digits(n, 1, 6) || is_error_code(n)));
        let split = w == "ps" && rest.first().is_some_and(|n| digits(n, 2, 4));
        let joined = w.strip_prefix("ps").is_some_and(|n| digits(n, 2, 4));
        named || split || joined
    }) || names_bare_alarm_number(text)
}

/// True if a 3 or 4 digit number directly follows "trigger", "raise" or "cause". Punctuation
/// between them breaks the pair (`Before skip triggers, $260-$263 hold ...`).
fn names_bare_alarm_number(text: &str) -> bool {
    let lower = text.to_lowercase();
    let tokens: Vec<&str> = lower.split_whitespace().collect();
    tokens.windows(2).any(|t| {
        let verb = ["trigger", "raise", "cause"].iter().any(|v| {
            t[0].strip_prefix(v)
                .is_some_and(|e| matches!(e, "" | "s" | "d" | "ed"))
        });
        verb && digits(t[1].trim_end_matches(['.', ',', ';', ')']), 3, 4)
    })
}

/// True if the text has a bare Mitsubishi program error number (`raises P150`).
fn names_program_error(text: &str) -> bool {
    words(text)
        .iter()
        .any(|w| w.strip_prefix('p').is_some_and(|n| digits(n, 2, 3)))
}

#[test]
fn alarm_number_rule_finds_each_form() {
    for text in [
        "causes alarm P70 or R-spec alarm",
        "suppress G-code combination error P45",
        "Illegal value causes Y51 PARAMETER ERROR 15.",
        "Using both options together causes alarm Y51;",
        "triggers operation error O170.",
        "cannot be restarted; E98 error occurs",
        "otherwise P460 error",
        "otherwise error 140 is raised",
        "otherwise error 94 is raised",
        "error message 101 is issued",
        "read-write errors 10 to 14",
        "listed under error category 600",
        "or error 539 occurs",
        "turret signals trigger alarm 08;",
        "MDI mode (P/S alarm 67)",
        "P/S alarm No.003",
        "raises P/S 067",
        "alarm INT 3111 if missing",
        "omit zeros on words and alarm with 807 when",
        "Alarm B 2242",
        "acts as a zero-length move and can trigger 807.",
    ] {
        assert!(names_alarm_number(text), "missed: {text}");
    }
    for text in [
        "raises an alarm",
        "triggers a P/S alarm",
        "a program error occurs if G41 is active",
        "its number is the P value plus 500",
        "Raises an alarm if O90xx is missing",
        "1 enables cancellation of following error; 0 disables it",
        "Pitch error comp is 0 to 0.007 mm",
        "a zero-length move and can raise an alarm",
        "the signal triggers 2 outputs",
        "Before skip triggers, $260-$263 hold the target point",
    ] {
        assert!(!names_alarm_number(text), "false hit: {text}");
    }
    assert!(names_program_error("doing it in arc mode raises P150."));
    assert!(names_program_error("can cause P941 or P942"));
    assert!(!names_program_error(
        "G05 P10000 or G05 P2 in the same block"
    ));
}

#[test]
fn batch_10_has_no_alarm_numbers() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut bad = Vec::new();
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let (s, q) = (f.subject.as_str(), f.qualifier.as_str());
            let p_is_error = c.starts_with("mitsubishi")
                && !s.starts_with("G54.1")
                && !P_IS_A_WORD.contains(&(s, q));
            for (field, text) in [
                ("subject", s),
                ("qualifier", q),
                ("object", f.object.as_str()),
                ("note", f.note.as_deref().unwrap_or("")),
            ] {
                if names_alarm_number(text) || (p_is_error && names_program_error(text)) {
                    bad.push(format!("{c} {s}: alarm number in {field}: {text}"));
                }
            }
            let lead = s.bytes().take_while(u8::is_ascii_digit).count();
            if (3..=4).contains(&lead) && s.as_bytes().get(lead) == Some(&b' ') {
                bad.push(format!("{c}: subject starts with an alarm number: {s}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} texts:\n{}", bad.len(), bad.join("\n"));
}
