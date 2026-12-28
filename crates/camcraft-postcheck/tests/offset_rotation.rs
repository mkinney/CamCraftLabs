//! The rotation of a work offset (G10 L2 with R, and its parameters #5230 to #5390): while an
//! offset has one, no position is checked (CamCraftLabs#663, reviews of its pull request). Our own
//! programs.

mod fragment;

use camcraft_postcheck::{Binding, Limits, Report};
use fragment::check;

const HEAD: &str =
    "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS500 M3\nG0 X0 Y0 Z0.4\n";
const ALL: [&str; 4] = [
    "linuxcnc",
    "tormach-pathpilot",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];

/// Checks `text` after `HEAD`, with travel limits in inches.
fn run(control: &str, text: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let json = r#"{"units":"in","source":"t","x":[-10,10],"y":[-5,5],"z":[-1,0.5]}"#;
    let l = Limits::from_json(json).expect("limits");
    let mut r = check(&format!("{HEAD}{text}\n"), &b, Some(&l)).expect("check");
    // A code that the control does not have is its own finding (tests/g_codes.rs), and so is a
    // G10 L20 with no axis word (tests/last_words.rs).
    r.findings
        .retain(|f| !["g-codes", "axis-word-required"].contains(&f.check));
    r
}

/// Whether a move past the Y limit after `text` is listed because of a rotated offset. If it is
/// not listed it must be a finding, or the block has moved the coordinates (tests/frame.rs).
fn rotated(control: &str, text: &str) -> bool {
    let r = run(control, &format!("{text}\nG0 X1 Y99"));
    let line = HEAD.lines().count() + text.lines().count() + 1;
    let listed = r
        .skipped
        .iter()
        .any(|s| s.line == line && s.reason.starts_with("a work offset is or may be rotated"));
    let line_reasons = r.skipped.iter().filter(|s| s.line == line);
    let mut reasons = line_reasons.map(|s| s.reason.as_str());
    let shifted = reasons.any(|t| t.starts_with("travel limits not applied"));
    // A P out of the control's range (P12 on LinuxCNC) is its own finding (tests/offset_number.rs).
    let ids: Vec<&str> = r
        .findings
        .iter()
        .map(|f| f.check)
        .filter(|c| *c != "offset-number")
        .collect();
    let want: &[&str] = if listed || shifted {
        &[]
    } else {
        &["soft-limit"]
    };
    assert_eq!(ids, want, "{control} {text}: {:?}", r.skipped);
    listed
}

#[test]
fn the_program_of_the_review_is_listed() {
    for c in ALL {
        for l in ["L2", "L20"] {
            let r = run(c, &format!("G10 {l} P1 R90\nG0 X8 Y0"));
            assert!(r.findings.is_empty(), "{c} {l}: {:?}", r.findings);
            assert_eq!(r.skipped.len(), 1, "{c} {l}: {:?}", r.skipped);
            assert_eq!(r.skipped[0].line, 8, "{c} {l}");
        }
    }
}

#[test]
fn a_rotation_of_any_offset_counts() {
    for c in ALL {
        for text in [
            "G10 L2 P1 R90",
            "G10 L2 P0 R-90",
            "R90 P1 L2 G10",
            "G10 L2 P1 X1 Y1 R0.5",
            "G10 L2 P2 R90",
            "G10 L2 P2 R90\nG55",
            "G10 L2 P12 R90",
            "G10 L2 P1 R#1",
            "G10 L2 P#1 R90",
            "G10 L#1 P1 R90",
            "G10 L20 P1 R90",
            "G10 L2 P1 R90\nG81 X1 Y1 Z-0.5 R0.1 F5\nG80",
        ] {
            assert!(rotated(c, text), "{c} {text}");
        }
    }
}

#[test]
fn a_g10_with_no_rotation_changes_nothing() {
    for c in ALL {
        for text in [
            "G10 L2 P1 R0",
            "G10 L20 P1 R0",
            "G10 L2 P1 X1 Y1",
            "G10 L20 P1 X0 Y0",
            // The R of a tool entry is a radius or a length.
            "G10 L1 P1 R0.25",
            "G10 L10 P1 R0.25",
            "G10 L12 P1 R0.25",
        ] {
            assert!(!rotated(c, text), "{c} {text}");
        }
    }
}

#[test]
fn r0_ends_the_rotation_of_its_own_offset_only() {
    for (text, want) in [
        ("G10 L2 P1 R90\nG10 L2 P1 R0", false),
        ("G10 L2 P1 R90\nG10 L2 P0 R0", false),
        ("G10 L2 P0 R90\nG10 L2 P1 R0", false),
        // The active offset is chosen before G10 runs, in any word order.
        ("G10 L2 P0 R90 G55\nG10 L2 P2 R0", false),
        ("G59.3\nG10 L2 P0 R90\nG10 L2 P9 R0", false),
        ("G10 L2 P1 R90\nG10 L2 P2 R0", true),
        ("G10 L2 P1 R90\nG10 L2 P2 R90\nG10 L2 P1 R0", true),
        ("G10 L2 P1 R90\nG55\nG10 L2 P0 R0", true),
        ("G10 L2 P1 R90\nG10 L2 P1 R#1", true),
        ("G10 L2 P1 R90\nG10 L20 P1 R0", true),
        ("G10 L2 P1 R90\nG10 L2 P1 X1", true),
        ("G10 L2 P1 R90\nG69", true),
        // It is not known which offset was rotated.
        ("G10 L2 P#1 R90\nG10 L2 P1 R0", true),
        ("G59 P7\nG10 L2 P0 R90\nG10 L2 P6 R0", true),
    ] {
        for c in ["linuxcnc", "tormach-pathpilot"] {
            assert_eq!(rotated(c, text), want, "{c} {text}");
        }
    }
}

#[test]
fn the_position_from_before_a_change_is_not_used() {
    for text in ["G10 L2 P1 R0", "G10 L2 P1 R90\nG10 L2 P1 R0"] {
        let r = run("linuxcnc", &format!("{text}\nG91\nG0 Z0.4"));
        assert!(r.findings.is_empty(), "{text}: {:?}", r.findings);
    }
}

#[test]
fn a_write_to_a_rotation_parameter_counts() {
    for (text, want) in [
        ("#5230 = 90", true),
        ("#5390 = #1", true),
        ("#1 = 2 #5250 = 45", true),
        ("#5230 = 45 #1 = 0", true),
        ("IF [#1 EQ 1] THEN #5230 = 90", true),
        ("#[5210 + 20 * #1] = 90", true),
        ("##1 = 90", true),
        ("#5230 = 90\nG10 L2 P1 R0", false),
        ("#5230 = 0", false),
        ("#5221 = 1.5", false),
        ("#1 = 90", false),
        ("#<angle> = 90", false),
    ] {
        for c in ["linuxcnc", "tormach-pathpilot"] {
            assert_eq!(rotated(c, text), want, "{c} {text}");
        }
    }
}

#[test]
fn a_rotation_that_may_have_run_counts() {
    for (text, want) in [
        ("o1 if [#1 EQ 1]\nG10 L2 P1 R90\no1 endif", true),
        (
            "G10 L2 P1 R90\no1 if [#1 EQ 1]\nG10 L2 P1 R0\no1 endif",
            true,
        ),
        ("o<a> sub\nG10 L2 P1 R90\no<a> endsub\no<a> call", true),
        ("o<a> sub\n#5230 = 90\no<a> endsub\no<a> call", true),
        // A definition that nothing calls does not run.
        ("o<a> sub\nG10 L2 P1 R90\no<a> endsub", false),
        // No line of the program rotates an offset.
        ("G10 L1 P1 R0.25\no<a> call", false),
    ] {
        let text = format!("{text}\nG90 G20 G17 G54");
        assert_eq!(rotated("linuxcnc", &text), want, "{text}");
    }
}
