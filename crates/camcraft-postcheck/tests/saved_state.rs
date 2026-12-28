//! The modal state that M70 and M73 save, M71 drops and M72 restores (CamCraftLabs#663). Our own
//! programs.

mod fragment;

use std::path::PathBuf;

use camcraft_postcheck::{Binding, Report, Severity};
use fragment::check;

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\nF100\n";
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const UNSAVED: &str = "M72 with no state saved before it by M70 or M73 at this call level";
/// An arc that is right in G90, G17, G91.1 and mm from X10 Y0.
const ARC: &str = "G2 X15 Y5 I0 J5";

fn run(control: &str, program: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(program, &b, None).expect("check")
}

/// The messages of the errors in `body` after [`HEAD`].
fn errors(control: &str, body: &str) -> Vec<String> {
    let r = run(control, &format!("{HEAD}{body}\n"));
    r.findings
        .into_iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.message)
        .collect()
}

/// The findings of any severity about the radius of an arc: a warning on PathPilot.
fn radius(control: &str, body: &str) -> usize {
    let r = run(control, &format!("{HEAD}{body}\n"));
    let hits = r.findings.iter().filter(|f| f.message.contains("radius"));
    hits.count()
}

#[test]
fn a_restore_needs_a_save_at_its_call_level() {
    for bad in ["M72", "M70\nM71\nM72", "M73\nM71\nM72", "M71\nM72"] {
        assert_eq!(errors(LINUXCNC, bad), [UNSAVED], "{bad}");
    }
    for good in ["M70\nM72", "M73\nM72", "M70\nM72\nM72", "M71\nM70\nM72"] {
        assert_eq!(errors(LINUXCNC, good), [""; 0], "{good}");
    }
    // The save of the caller is not that of the subroutine, and the other way round.
    let sub = |body: &str, main: &str| format!("o1 sub\n{body}\no1 endsub\n{HEAD}{main}\nM30\n");
    let lines = |p: &str| -> Vec<usize> {
        let r = run(LINUXCNC, p);
        let hits = r.findings.iter().filter(|f| f.message == UNSAVED);
        hits.map(|f| f.line).collect()
    };
    assert_eq!(lines(&sub("M72", "M70\no1 call")), [2]);
    assert_eq!(lines(&sub("M70", "o1 call\nM72")), [12]);
    assert_eq!(lines(&sub("M70\nM72", "M70\no1 call\nM72")), [0; 0]);
}

#[test]
fn a_restore_that_may_have_no_save_is_listed() {
    let listed = |control: &str, body: &str| {
        let r = run(control, &format!("{HEAD}{body}\n"));
        assert!(
            !r.findings.iter().any(|f| f.message == UNSAVED),
            "{control} {body}"
        );
        r.skipped.iter().any(|s| s.reason.starts_with("M72"))
    };
    for body in ["o1 if [#1 EQ 1]\nM70\no1 endif\nM72", "M#1\nM72"] {
        assert!(listed(LINUXCNC, body), "{body}");
    }
    // No page of PathPilot says what it does.
    assert!(listed(PATHPILOT, "M72"));
    assert!(!listed(PATHPILOT, "M70\nM72"));
}

#[test]
fn the_modes_come_back() {
    for control in [LINUXCNC, PATHPILOT] {
        for change in ["G91", "G18", "G20", "G90.1"] {
            let arc = format!("G0 X10 Y0\nM70\n{change}\nM72\n{ARC}");
            assert_eq!(radius(control, &arc), 0, "{control} {change}");
            // Without the restore the same arc is wrong.
            assert_eq!(
                radius(control, &arc.replace("M72\n", "")),
                1,
                "{control} {change}"
            );
        }
        for (save, change, step) in [
            ("G94", "G93", "G1 X1"),
            ("F100", "F0", "G1 X1"),
            ("G40", "G41 D1", "G18\nG17"),
        ] {
            let p = format!("{save}\nM70\n{change}\nM72\n{step}");
            assert_eq!(errors(control, &p), [""; 0], "{control} {change}");
        }
    }
}

#[test]
fn the_faults_of_a_restored_mode_are_found() {
    let arc = format!("G0 X10 Y0\nG91\nM70\nG90\nM72\n{ARC}");
    assert_eq!(errors(LINUXCNC, &arc).len(), 1);
    // Radius 5 and then 6 in G18; in G17 the same block has no finding.
    let plane = "G0 X10 Y0\nG18\nM70\nG17\nM72\nG0 Z5\nG2 X10 Z16 I0 K5";
    assert_eq!(errors(LINUXCNC, plane).len(), 1);
    assert_eq!(errors(LINUXCNC, &plane.replace("M72\n", "")), [""; 0]);
    let feed = "G93\nM70\nG94 F100\nM72\nG1 X1";
    assert_eq!(
        errors(LINUXCNC, feed),
        ["G93 is on and this feed move has no F"]
    );
}

/// The tool offset can be one of X, Y or Z. When it has changed since the save, no position is known
/// after the restore, and an arc is listed instead of passed.
#[test]
fn a_restored_tool_offset_leaves_no_position() {
    let listed = |body: &str| {
        let r = run(LINUXCNC, &format!("{HEAD}{body}\n"));
        assert_eq!(r.findings, [], "{body}");
        r.skipped.iter().any(|s| s.reason.contains("unknown XY"))
    };
    for (set, to, arc) in [
        ("G43.1 X10", "G0 X10 Y0", "G2 X15 Y5 I5 J0"),
        ("G43.1 Y10", "G0 X0 Y10", "G2 X5 Y15 I0 J5"),
        ("G43.2 X10", "G0 X10 Y0", "G2 X15 Y5 I5 J0"),
        ("G43 H2", "G0 X10 Y0", "G2 X15 Y5 I0 J5"),
        ("T2 M6", "G0 X10 Y0", "G2 X15 Y5 I0 J5"),
        ("o9 call", "G0 X10 Y0", "G2 X15 Y5 I0 J5"),
        ("o1 if [#1]\nG49\no1 endif", "G0 X10 Y0", "G2 X15 Y5 I0 J5"),
    ] {
        let p = format!("G49\nM70\n{set}\n{to}\nM72\n{arc}");
        assert!(listed(&p), "{p}");
    }
    // The offset is that of the save, also after a second restore.
    let p = format!("M70\nG49\nM72\nG0 X10 Y0\nM72\n{ARC}");
    assert!(!listed(&p));
}

#[test]
fn the_motion_mode_does_not_come_back() {
    // G1 stays on, so the last block is a feed move, and it has no feed.
    let p = "G0 X1\nM70\nG1 X2\nF0\nX3";
    assert_eq!(errors(LINUXCNC, p).len(), 1);
    let p = "F0\nG0 X1\nM70\nG1 X2 F100\nM72\nX3";
    assert_eq!(errors(LINUXCNC, p), ["feed move and F is zero"]);
}

#[test]
fn a_call_leaves_the_save_of_its_caller() {
    for call in ["o9 call", "M98 P9"] {
        let p = format!("M70\n{call}\nM72\nG0 X10 Y0\nG2 X10 Y20 I0 J5");
        assert_eq!(errors(LINUXCNC, &p).len(), 1, "{call}");
        let p = p.replace("M72\n", "");
        assert_eq!(errors(LINUXCNC, &p), [""; 0], "{call}: modes not known");
    }
}

#[test]
fn the_codes_mean_nothing_on_a_control_with_no_such_fact() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        let with = run(control, &format!("{HEAD}M70\nG91\nM72\nG1 X1\nM30\n"));
        let r = &with.findings;
        assert!(!r.iter().any(|f| f.message.contains("M72")), "{control}");
        assert!(!with.skipped.iter().any(|s| s.reason.contains("M72")));
    }
}

/// The lines with a finding of a program that the rs274 lane runs too; `None` when the harness is
/// absent.
fn lines(name: &str) -> Option<Vec<usize>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../harness/postcheck-rs274/saved-state")
        .join(name);
    let text = std::fs::read_to_string(path).ok()?;
    let r = run(LINUXCNC, &text);
    Some(r.findings.iter().map(|f| f.line).collect())
}

#[test]
fn the_harness_programs_have_their_findings() {
    let Some(faults) = lines("faults.ngc") else {
        eprintln!("skipped: no harness programs");
        return;
    };
    assert_eq!(faults, [10, 14, 21, 28, 35, 39]);
    assert_eq!(lines("clean.ngc"), Some(Vec::new()));
    // rs274 has three errors here; the checker lists the lines.
    assert_eq!(lines("differ-not-followed.ngc"), Some(Vec::new()));
    assert_eq!(lines("spindle.ngc"), Some(vec![21]));
    assert_eq!(lines("sub.ngc"), Some(vec![3]));
}
