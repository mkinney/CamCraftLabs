//! The words that a threading move (G33, G33.1), M61, G52 and G53 need in their block
//! (CamCraftLabs#663). Our own programs.

mod fragment;

use std::path::PathBuf;

use camcraft_postcheck::{Binding, Severity};
use fragment::check;

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\nF100\n";
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";

/// Severity and message of each finding on one block after [`HEAD`].
fn found(control: &str, block: &str) -> Vec<(Severity, String)> {
    let b = Binding::builtin(control).expect("binding");
    let r = check(&format!("{HEAD}{block}\n"), &b, None).expect("check");
    r.findings
        .into_iter()
        .map(|f| (f.severity, f.message))
        .collect()
}

fn one(severity: Severity, message: &str) -> Vec<(Severity, String)> {
    vec![(severity, message.to_string())]
}

#[test]
fn a_threading_move_needs_its_lead_and_an_axis() {
    for (control, severity) in [(LINUXCNC, Severity::Error), (PATHPILOT, Severity::Warning)] {
        for code in ["G33", "G33.1"] {
            assert_eq!(
                found(control, &format!("{code} Z-5")),
                one(severity, &format!("{code} with no K word")),
                "{control}"
            );
            assert_eq!(
                found(control, &format!("{code} K1")),
                one(severity, &format!("{code} with no axis word")),
                "{control}"
            );
            for good in ["Z-5 K1", "X1 Z-5 K1", "X1 K1", "A9 K1", "Z-5 K1\nM8\nX1 K2"] {
                assert_eq!(found(control, &format!("{code} {good}")), [], "{control}");
            }
        }
    }
}

#[test]
fn each_later_block_of_a_thread_needs_its_own_lead() {
    for (control, severity) in [(LINUXCNC, Severity::Error), (PATHPILOT, Severity::Warning)] {
        for code in ["G33", "G33.1"] {
            assert_eq!(
                found(control, &format!("{code} Z-5 K1\nZ-6 K1\nZ-7")),
                one(severity, &format!("move in {code} with no K word")),
                "{control}"
            );
            // No move of the thread: another mode, or a code that takes the axis words itself.
            for other in ["G0 Z5", "G1 Z5", "G92 Z5", "G10 L2 P1 Z0", "G28 Z5", "S900"] {
                let body = format!("{code} Z-5 K1\n{other}");
                assert_eq!(found(control, &body), [], "{control} {body}");
            }
        }
        // After a call the mode is not known.
        assert_eq!(found(control, "G33 Z-5 K1\nM98 P5\nZ-6"), []);
    }
}

/// A later block is a move of the thread with a word of any axis letter, not only X, Y and Z.
#[test]
fn a_later_block_needs_its_lead_with_each_axis_letter() {
    for (control, severity) in [(LINUXCNC, Severity::Error), (PATHPILOT, Severity::Warning)] {
        for code in ["G33", "G33.1"] {
            for axis in ["X", "Y", "Z", "A", "B", "C", "U", "V", "W"] {
                for first in ["Z-5 K1".to_string(), format!("{axis}1 K1")] {
                    let body = format!("{code} {first}\n{axis}2");
                    assert_eq!(
                        found(control, &body),
                        one(severity, &format!("move in {code} with no K word")),
                        "{control} {body}"
                    );
                    let good = format!("{body} K1");
                    assert_eq!(found(control, &good), [], "{control} {good}");
                }
            }
            // No move of the thread: another mode, or a code that takes the axis words itself.
            for other in ["G0 A2", "G1 A2", "G92 A2", "G10 L2 P1 A0", "G28 A2"] {
                let body = format!("{code} A1 K1\n{other}");
                assert_eq!(found(control, &body), [], "{control} {body}");
            }
        }
    }
}

/// A block with `#` or `[` is not evaluated: it has no finding, also with a word missing, and the
/// report lists it.
#[test]
fn a_block_with_an_expression_is_listed_and_not_checked() {
    for control in [LINUXCNC, PATHPILOT] {
        let b = Binding::builtin(control).expect("binding");
        for body in [
            "G33 Z[1-2] K1",
            "G33 Z[1-2]",
            "G33.1 K[1]",
            "G33 Z-1 K1\nZ[1-3]",
            "G33 Z-1 K1\nA[1]",
            "M61 Q[2]",
            "M61 Q[0-1]",
            "G53 Z[1]",
            "#1=2\nM61 Q#1",
            "#1=2\nG33 Z#1",
        ] {
            let program = format!("{HEAD}{body}\n");
            let r = check(&program, &b, None).expect("check");
            assert_eq!(r.findings, [], "{control} {body}");
            let last = r.skipped.last().map(|s| (s.line, s.reason.as_str()));
            let line = program.lines().count();
            assert_eq!(
                last,
                Some((line, "macro statement, not evaluated")),
                "{control} {body}"
            );
        }
    }
}

#[test]
fn m61_needs_a_tool_number_that_is_not_negative() {
    for control in [LINUXCNC, PATHPILOT] {
        assert_eq!(
            found(control, "M61"),
            one(Severity::Error, "M61 with no Q word")
        );
        assert_eq!(
            found(control, "M61 Q-1"),
            one(Severity::Error, "M61 Q-1 is below 0")
        );
        for good in ["M61 Q0", "M61 Q7"] {
            assert_eq!(found(control, good), [], "{control} {good}");
        }
    }
}

#[test]
fn g53_and_g52_need_an_axis_word() {
    for control in [LINUXCNC, PATHPILOT] {
        // LinuxCNC refuses a G53 that is alone, also when G0 is on (HEAD ends in G0).
        let alone = if control == LINUXCNC {
            Severity::Error
        } else {
            Severity::Warning
        };
        assert_eq!(found(control, "G53"), one(alone, "G53 with no axis word"));
        for bare in ["G0 G53", "G53 G1"] {
            assert_eq!(
                found(control, bare),
                one(Severity::Warning, "G53 with no axis word"),
                "{control} {bare}"
            );
        }
        for good in ["G53 X0", "G53 G0 Z0", "G0 G53 A0"] {
            assert_eq!(found(control, good), [], "{control} {good}");
        }
    }
    assert_eq!(
        found(LINUXCNC, "G52"),
        one(Severity::Error, "G52 with no axis word")
    );
    assert_eq!(found(LINUXCNC, "G52 X0"), []);
}

#[test]
fn a_control_with_no_such_fact_says_nothing() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        for block in ["G33 Z-5", "G33 K1", "M61", "G53", "G52"] {
            let hits = found(control, block);
            assert!(
                !hits.iter().any(|(_, m)| m.contains("with no")),
                "{control} {block}: {hits:?}"
            );
        }
    }
}

/// The lines with a finding of a program that the rs274 lane runs too; `None` when the harness is
/// absent.
fn lines(name: &str) -> Option<Vec<usize>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../harness/postcheck-rs274/needed-words")
        .join(name);
    let text = std::fs::read_to_string(path).ok()?;
    let b = Binding::builtin(LINUXCNC).expect("binding");
    let r = camcraft_postcheck::check(&text, &b, None).expect("check");
    Some(r.findings.iter().map(|f| f.line).collect())
}

#[test]
fn the_harness_programs_have_their_findings() {
    let Some(faults) = lines("faults.ngc") else {
        eprintln!("skipped: no harness programs");
        return;
    };
    assert_eq!(faults, [8, 9, 10, 11, 12, 13, 14, 16, 18, 20]);
    // A later block of the thread with each axis letter that rs274 reads (not U, V, W),
    // in G33 and in G33.1.
    let axes: Vec<usize> = (9..=14).chain(17..=22).collect();
    assert_eq!(lines("faults-axes.ngc"), Some(axes));
    assert_eq!(lines("clean.ngc"), Some(Vec::new()));
    // A G53 with G0 or G1 and no axis word: rs274 takes it, and the page asks for the word.
    assert_eq!(lines("warn-g53.ngc"), Some(vec![8, 9]));
    // The same for G10 L20. It refuses L10 and L11.
    assert_eq!(lines("warn-g10.ngc"), Some(vec![8]));
    assert_eq!(lines("faults-g10.ngc"), Some(vec![8, 9]));
    assert_eq!(lines("clean-g10.ngc"), Some(Vec::new()));
}
