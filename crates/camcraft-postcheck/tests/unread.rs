//! Blocks with a word that cannot be read are listed, and nothing from before them is used after
//! them (CamCraftLabs#663, review of its pull request). Our own programs.

use camcraft_postcheck::{Binding, Limits, Report, check};

const HEAD: &str =
    "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS500 M3\nG0 X0 Y0 Z0.4\n";
const ALL: [&str; 4] = [
    "linuxcnc",
    "tormach-pathpilot",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];

/// Checks a whole program, with travel limits in inches.
fn whole(control: &str, text: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let json = r#"{"units":"in","source":"t","x":[-10,10],"y":[-5,5],"z":[-1,0.5]}"#;
    let l = Limits::from_json(json).expect("limits");
    check(text, &b, Some(&l)).expect("check")
}

fn run(control: &str, text: &str) -> Report {
    whole(control, &format!("{HEAD}{text}\n"))
}

fn ids(r: &Report) -> Vec<&str> {
    r.findings.iter().map(|f| f.check).collect()
}

#[test]
fn a_word_that_cannot_be_read_is_listed() {
    for c in ALL {
        for (text, reason) in [
            ("G1 X Y1 F10", "\"X\" has no number"),
            ("G1 X1..2 Y1 F10", "\"X1..2\" has two decimal points"),
            ("G1 X--1 Y1 F10", "\"X-\" has no number"),
            ("G1 X1 Y1 F", "\"F\" has no number"),
            ("G0 X1 2 Y0", "\"2\" has no address letter"),
            ("G0 X1\t2 Y0", "\"2\" has no address letter"),
            ("G0 X1(a)2 Y0", "\"2\" has no address letter"),
            ("G0 X1,2 Y0", "\"2\" has no address letter"),
            ("12", "\"12\" has no address letter"),
            ("G0 X1 X50 Y0", "X is given twice"),
            ("G1 X1 F10 F99", "F is given twice"),
            ("G0 X1 (open Y50", "the comment \"(open Y50\" is not closed"),
            (
                "G0 X1 (a) (b ; Y50",
                "the comment \"(b ; Y50\" is not closed",
            ),
            ("(T2 M6", "the comment \"(T2 M6\" is not closed"),
        ] {
            let r = run(c, text);
            assert!(r.findings.is_empty(), "{c} {text}: {:?}", r.findings);
            assert_eq!(r.skipped_total, 1, "{c} {text}: {:?}", r.skipped);
            assert_eq!(r.skipped[0].line, 7, "{c} {text}");
            let got = &r.skipped[0].reason;
            assert!(got.starts_with(reason), "{c} {text}: {got}");
        }
    }
}

#[test]
fn blocks_that_can_be_read_are_still_checked() {
    for c in ALL {
        for text in [
            "G0 X12 Y0",
            "G0 X 12 Y0",
            "/G0 X12. Y+0",
            "g0x12y0 (1..2 X)",
        ] {
            let r = run(c, text);
            assert_eq!(ids(&r), ["soft-limit"], "{c} {text}");
            assert!(r.skipped.is_empty(), "{c} {text}: {:?}", r.skipped);
        }
        let r = run(c, "G0 G90 X1 M8 M9\nG1 X1 F10");
        assert!(r.skipped.is_empty(), "{c}: {:?}", r.skipped);
    }
}

#[test]
fn nothing_from_before_the_block_is_used_after_it() {
    for c in ALL {
        // The X of the bad block is not known, so the end of the incremental move is not either.
        let r = run(c, "G0 X9\nG0 X1..2\nG91\nG0 X5");
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
        // A program that sets its modes again is checked again.
        let r = run(c, "G0 X1..2\nG90 G20\nG0 X12 Y0");
        assert_eq!(ids(&r), ["soft-limit"], "{c}: {:?}", r.skipped);
    }
}

#[test]
fn a_transform_that_the_block_may_start_counts() {
    for c in ALL {
        for text in [
            "G X0 Y0 R90",
            "G6..8 X0 Y0 R90",
            "G6 8 X0 Y0 R90",
            "G68 X0 Y0 R9 0",
            "G10 L2 P1 R",
            "G10 L2 P1 R9..0",
            "G10 L2 P1 R0 R90",
            "G10 L1 L2 P1 R90",
            "G10 L1 L2 P1 R#1",
            "(G68 X0 Y0 R90",
            "(cut (G 68 X0 Y0 R90",
            "G0 X1 (a) (G10 L2 P1 R90",
            "#1=2 (G10 L2 P1 R90",
            "(#5230=90",
        ] {
            let r = run(c, &format!("{text}\nG90 G20 G17 G54\nG0 X8 Y0"));
            assert!(r.findings.is_empty(), "{c} {text}: {:?}", r.findings);
            let move_listed = r.skipped.iter().any(|s| s.line == 9);
            assert!(move_listed, "{c} {text}: {:?}", r.skipped);
        }
    }
}

#[test]
fn an_address_given_twice_beside_an_expression_is_not_followed() {
    for c in ALL {
        let r = run(c, "G1 X1 X9 Y#1 F10\nG91\nG0 X9.5");
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
    }
}

#[test]
fn a_program_number_hides_no_missing_state() {
    for mark in ["% (PART)", ":1234", "%O1234", "\u{feff}%", "\u{feff}(PART)"] {
        let r = whole("linuxcnc", &format!("{mark}\nG20 G90 G17\nG0 X1 Y1"));
        assert_eq!(ids(&r), ["set-before-motion"], "{mark}: {:?}", r.skipped);
        assert_eq!(r.skipped[0].line, 1, "{mark}");
    }
}

#[test]
fn an_open_comment_beside_an_expression_is_not_followed() {
    for c in ALL {
        for text in ["G1 Y#1 F10 (a X9", "G1 Y#1 F10 (X9", "#1=2 (X9"] {
            let r = run(c, &format!("G0 X0\n{text}\nG91\nG0 X9.5\nG0 X9.5"));
            assert!(r.findings.is_empty(), "{c} {text}: {:?}", r.findings);
        }
    }
}

#[test]
fn a_jump_in_an_open_comment_counts() {
    for c in ALL {
        let r = run(c, "(GOTO 20\nG90 G20 G17 G54\nG0 X9 Y0\nN20 G91 G0 X5");
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
    }
}

#[test]
fn the_flow_of_o_words_is_kept_beside_an_open_comment() {
    let text = "o1 if [#1 EQ 1] (open\nG0 X1\no1 endif (open\nG90 G20\nG0 X12 Y0";
    let r = run("linuxcnc", text);
    assert_eq!(ids(&r), ["soft-limit"], "{:?}", r.skipped);
}

#[test]
fn text_after_a_semicolon_is_a_block_where_a_fact_says_so() {
    for c in ALL {
        let ends = ["haas-ngc-mill", "fanuc-0if-mc"].contains(&c);
        let r = run(c, "G0 X1 ; Y50");
        assert_eq!(ids(&r).len(), usize::from(ends), "{c}: {:?}", r.findings);
        let r = run(c, "G0 X2;\nG0 X1 ; go on");
        assert_eq!(r.skipped_total, usize::from(ends), "{c}: {:?}", r.skipped);
        // A semicolon in a comment is text on all of them.
        let r = run(c, "G0 X1 (a; Y50) Y1");
        assert!(r.findings.is_empty() && r.skipped.is_empty(), "{c}");
    }
}
