//! The travel limits belong to the coordinates of the job: after a code that changes them, a move
//! is listed as not checked. Our own programs.

use camcraft_postcheck::{Binding, Limits, Report, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS500 M3\nG0 X0 Y0 Z10\n";
const ALL: [&str; 4] = [
    "linuxcnc",
    "tormach-pathpilot",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];

fn whole(control: &str, text: &str, limits: bool) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let json = r#"{"units":"mm","source":"t","x":[-100,100],"y":[-100,100],"z":[-50,50]}"#;
    let l = Limits::from_json(json).expect("limits");
    check(text, &b, limits.then_some(&l)).expect("check")
}

fn run(control: &str, text: &str) -> Report {
    whole(control, &format!("{HEAD}{text}\n"), true)
}

/// The lines after `HEAD` that are listed because the limits do not apply.
fn not_applied(r: &Report) -> Vec<usize> {
    let head = HEAD.lines().count();
    let skips = r.skipped.iter();
    skips
        .filter(|s| s.reason.starts_with("travel limits not applied"))
        .map(|s| s.line - head)
        .collect()
}

fn soft_limits(r: &Report) -> usize {
    let hits = r.findings.iter();
    hits.filter(|f| f.check == "soft-limit").count()
}

#[test]
fn a_move_after_a_change_of_the_coordinates_is_listed() {
    for c in ALL {
        for text in [
            "G92 X0",
            "G52 X80",
            "G10 L2 P1 X500",
            "G10 L20 P1 X0",
            "G10 P1 X500",
            "G10 L2 P#1 X500",
            "G10 L2 P1 X#1",
            "G92 X#1",
            "G52 X[#1]",
            "G55",
            "#5221 = 500",
            "#[5201 + 20 * #1] = 500",
        ] {
            let r = run(c, &format!("{text}\nG0 X90\nG1 X91 F100"));
            assert_eq!(not_applied(&r), [2, 3], "{c} {text}: {:?}", r.skipped);
            assert_eq!(soft_limits(&r), 0, "{c} {text}");
            assert!(r.incomplete(), "{c} {text}");
        }
    }
}

#[test]
fn parameter_input_can_write_the_work_offset() {
    for c in ALL {
        for l in ["L50", "L52", "L70"] {
            let text = format!("G10 {l}\nN5221 P1 R500.\nG11\nG90 G54\nG0 X120");
            let r = run(c, &text);
            assert_eq!(not_applied(&r), [5], "{c} {l}: {:?}", r.skipped);
            assert_eq!(soft_limits(&r), 0, "{c} {l}");
        }
        // Tool life data has no place in it.
        let r = run(c, "G10 L3\nG11\nG0 X120");
        assert_eq!(soft_limits(&r), 1, "{c}: {:?}", r.skipped);
    }
}

#[test]
fn the_coordinates_of_the_job_are_checked_again() {
    for c in ALL {
        for text in [
            "G55\nG0 X1\nG54",
            "G52 X80\nG0 X1\nG52 X0",
            "G10 L2 P2 X500",
            "G10 L10 P1 X1",
            "G54",
            "M98 P1000\nG90 G21 G17 G54",
        ] {
            let r = run(c, &format!("{text}\nG0 X120"));
            assert_eq!(soft_limits(&r), 1, "{c} {text}: {:?}", r.skipped);
        }
    }
}

#[test]
fn a_change_that_may_have_run_counts() {
    let text = "o1 if [#1 EQ 1]\nG55\no1 endif\nG90 G21 G17\nG0 X90";
    let r = run("linuxcnc", text);
    assert_eq!(not_applied(&r), [5], "{:?}", r.skipped);
}

#[test]
fn an_end_point_that_is_not_known_is_listed() {
    for c in ALL {
        let text = "G21 G17 G91 G94 G54\nG0 X500\nG90\nG0 X1\n";
        let r = whole(c, text, true);
        let named = r.skipped.iter().filter(|s| s.reason.contains("limit of X"));
        let lines: Vec<usize> = named.map(|s| s.line).collect();
        assert_eq!(lines, [2], "{c}: {:?}", r.skipped);
    }
}

#[test]
fn without_limits_nothing_is_listed() {
    let r = whole("linuxcnc", &format!("{HEAD}G55\nG0 X90\n"), false);
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
    assert!(!r.incomplete());
}

#[test]
fn lone_carriage_returns_end_a_line_and_are_listed() {
    let text = format!("{HEAD}G0 X120\n");
    let r = whole("linuxcnc", &text.replace('\n', "\r"), true);
    assert_eq!(soft_limits(&r), 1, "{:?}", r.skipped);
    assert!(r.incomplete());
    let r = whole("linuxcnc", &text.replace('\n', "\r\n"), true);
    assert_eq!(soft_limits(&r), 1);
    assert!(!r.incomplete(), "{:?}", r.skipped);
}

#[test]
fn an_empty_program_is_incomplete() {
    for text in ["", "\n\n"] {
        assert!(whole("linuxcnc", text, true).incomplete());
    }
}
