//! Tests of what the engine lists as not checked, on our own small programs.

use super::*;
use crate::check::{lint, lint_report};
use crate::rules::RuleSet;

fn set(control: &str) -> RuleSet {
    RuleSet::from_toml(crate::builtin::rules_toml(control).unwrap()).unwrap()
}

const FANUC: &str = "fanuc-0if-mc";

/// The lines that `rule` fires on.
fn fires(control: &str, rule: &str, text: &str) -> Vec<usize> {
    let found = lint(text, &set(control));
    let hits = found.iter().filter(|f| f.rule == rule);
    hits.map(|f| f.line).collect()
}

fn why(control: &str, text: &str) -> Vec<(usize, String)> {
    let r = lint_report(text, &set(control));
    r.unchecked
        .into_iter()
        .map(|u| (u.line, u.reason))
        .collect()
}

#[test]
fn a_block_with_an_expression_is_listed_as_not_checked() {
    let plain = "O1000\nG90 G54 G00 X0. Y0.\nG01 X5 Y5\nM30\n";
    assert_eq!(fires(FANUC, "FANUC-0IF-MC-01", plain), [3]);
    assert_eq!(why(FANUC, plain), []);
    let list = lint_report(&plain.replace("Y5", "Y5 Z[0]"), &set(FANUC)).unchecked;
    let want = Unchecked {
        line: 3,
        reason: "macro statement".into(),
        block: "G01 X5 Y5 Z[0]".into(),
    };
    assert_eq!(list, [want]);
}

#[test]
fn the_codes_of_a_macro_statement_change_the_modal_state() {
    let rule = "FANUC-0IF-MC-08";
    for on in [
        "G01 G41 D1 X1. F100.",
        "G01 G41 D#1 X1. F100.",
        "G01 G41 D[#1+1] X#2 F#3",
    ] {
        let text = format!("G21 G17 G90 G54 G00 X0. Y0.\n{on}\nG18\nM30\n");
        assert_eq!(fires(FANUC, rule, &text), [3], "{on}");
        // Compensation is off again, also by a block with an expression.
        let off = text.replace("G18\n", "G01 G40 X#1\nG18\n");
        assert_eq!(fires(FANUC, rule, &off), [0usize; 0], "{on}");
    }
}

#[test]
fn a_word_with_an_expression_is_given() {
    let rule = "FANUC-0IF-MC-03";
    let feed = |f: &str| format!("G90 G54 G00 X0. Y0.\nG01 X1. {f}\nX2.\nM30\n");
    // G01 stands in a macro statement: the next block moves at a feed that no F gives.
    assert_eq!(fires(FANUC, rule, &feed("Y#1")), [3]);
    for f in ["F#1", "F[#1*2.]", "F=#1", "Y#1 F100.", "FOO F100."] {
        assert_eq!(fires(FANUC, rule, &feed(f)), [0usize; 0], "{f}");
    }
}

#[test]
fn an_unknown_code_leaves_no_state_that_a_rule_fires_on() {
    // On: compensation. Then any code: it may be off, and the plane may be G18 already.
    for any in ["G#1", "IF [#1 EQ 1] G40 X1.", "#1=2 G40 X#1"] {
        let text = format!("G17 G90 G54 G00 X0. Y0.\nG01 G41 D1 X1. F100.\n{any}\nG18\n");
        assert_eq!(fires(FANUC, "FANUC-0IF-MC-08", &text), [0usize; 0], "{any}");
    }
    // A mode that the program sets again is known again.
    let text = "G#1\nG17\nG01 G41 D1 X1. F100.\nG18\n";
    assert_eq!(fires(FANUC, "FANUC-0IF-MC-08", text), [4]);
    // An assignment and a jump change no code: the state before them stays.
    let text = "G17\nG01 G41 D1 X1. F100.\n#5221=2.\nIF [#1 GT 2] GOTO 5\nG18\n";
    assert_eq!(fires(FANUC, "FANUC-0IF-MC-08", text), [5]);
}

#[test]
fn an_address_given_twice_is_not_checked() {
    let drill = |q: &str| {
        format!("G21 G17 G90 G54 G0 X0. Y0.\nG98 G83 X0. Y0. Z-10. R1. {q} F100.\nG80\nM30\n")
    };
    assert_eq!(why(FANUC, &drill("Q1.")), []);
    let got = why(FANUC, &drill("Q1. Q0"));
    assert_eq!(got.len(), 1);
    assert!(
        got[0].0 == 2 && got[0].1.starts_with("Q is given twice"),
        "{got:?}"
    );
    for good in [
        "G65 P9010 I1. J2. K3. I4. J5. K6.",
        "G02 X1. Y1. R5. ,R1. F100.",
        "G90 G54 G17 G01 X1. F1. M8 M3",
        "N10 G01 X1. (X2. X3.) F1.",
        "G01 X1. Y2. , R3. F1.",
    ] {
        assert_eq!(why(FANUC, good), [], "{good}");
    }
    // The text of a comment and a `,R` excuse no other address.
    for control in [FANUC, "linuxcnc", "haas-ngc-mill"] {
        for (bad, letter) in [
            ("G98 G83 X0. Y0. Z-10. R1. Q1. Q0 F100. (PECK: DEEP)", 'Q'),
            ("G01 X5. X50. F100. (X, CLEAR)", 'X'),
            ("G01 X5. X50. F100. (SIDE, ROUGH)", 'X'),
            ("G01 X5. X50. F100. ; A: B", 'X'),
            ("G01 X5. X50. ,R1. F100.", 'X'),
            ("G02 X1. Y1. R5. R6. ,R1. F100.", 'R'),
            ("G01 X5. ,R1. ,R2. F100.", 'R'),
            ("G01 X5. Y1. ,C1. R1. R2. F100.", 'R'),
            ("G65 P9010 X1. X2.", 'X'),
        ] {
            let got = why(control, bad);
            let said = format!("{letter} is given twice");
            assert!(
                got.len() == 1 && got[0].1.starts_with(&said),
                "{bad}: {got:?}"
            );
        }
    }
    let tnc = "%P G71 *\nN10 G200 Q200=2 Q201=-20 Q206=150*\nN99999999 %P G71 *\n";
    assert_eq!(why("heidenhain-tnc640", tnc), []);
}

#[test]
fn a_word_that_cannot_be_read_is_listed_when_no_rule_reports_it() {
    for (bad, raw) in [
        ("G01 X5. Y F100.", "`Y`"),
        ("G01 X1.2.3 F100.", "`X1.2.3`"),
        ("G01 5. X1. F100.", "`5.`"),
        ("G01 X- F100.", "`X-`"),
    ] {
        for control in ["linuxcnc", "haas-ngc-mill"] {
            let got = why(control, bad);
            assert!(got.len() == 1 && got[0].1.contains(raw), "{bad}: {got:?}");
        }
        // Here a rule reports it.
        assert_eq!(why(FANUC, bad), [], "{bad}");
        assert!(!lint(bad, &set(FANUC)).is_empty(), "{bad}");
    }
    for good in ["/2 G01 X1. F100.", ":1000\nG21", "\u{feff}%O1000\nG21"] {
        assert_eq!(why("linuxcnc", good), [], "{good}");
    }
    assert_eq!(why("linuxcnc", "G01 X5. :50 F100.").len(), 1);
}

#[test]
fn a_cr_ends_a_line_and_is_listed() {
    let text = "O1000\nG90 G54 G00 X0. Y0.\nG01 X5 Y5\nM30\n";
    let want = lint(text, &set(FANUC));
    assert!(!want.is_empty());
    for ends in ["\r", "\r\n", "\r\r\n"] {
        let t = text.replace('\n', ends);
        assert_eq!(lint(&t, &set(FANUC)), want, "{ends:?}");
        assert_eq!(why(FANUC, &t).len(), usize::from(ends == "\r"), "{ends:?}");
    }
    let one = "O1000\nG90 G54 G00 X0. Y0.\rG01 X5. Y5.\nM30\n";
    assert_eq!(why(FANUC, one), [(1, LINE_ENDS.to_string())]);
}

#[test]
fn a_program_with_no_block_is_not_checked() {
    for text in ["", "\n\n", "%\n(only a comment)\n%\n"] {
        let got = why(FANUC, text);
        assert_eq!(got.len(), 1, "{text:?}");
        assert!(got[0].1.contains("no block"), "{got:?}");
    }
}

#[test]
fn words_of_other_dialects_are_read_as_far_as_they_are_words() {
    let read = |t: &str| {
        let s = scan(t, &["NORM".to_string()]);
        let show = |w: &[Word]| -> Vec<String> {
            let one = |w: &Word| {
                format!(
                    "{}{}",
                    w.letter,
                    w.value.map_or("?".into(), |v| v.to_string())
                )
            };
            w.iter().map(one).collect()
        };
        (show(&s.words).join(" "), show(&s.later).join(" "))
    };
    let two = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        read("G1 G41 NORM X=IC(5) F=R1 M8"),
        two("G1 G41 X? F? M8", "")
    );
    assert_eq!(
        read("S2=3000 M2=3 G1 X-1.5Y#<a b>Z2"),
        two("S? M? G1 X-1.5 Y? Z2", "")
    );
    assert_eq!(read("G1 X10 RND=[#1 + 5] F100"), two("G1 X10", "F100"));
    assert_eq!(read("N5 WHILE [#1 LT 2] DO1"), two("N5", ""));
    assert_eq!(read("/G1 X##1 (G2) ; G3"), two("G1 X?", ""));
}
