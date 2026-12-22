//! Canned-cycle words on LinuxCNC and PathPilot: a repeat count L that is not a positive integer,
//! a negative dwell P, and (LinuxCNC) rotary axis words or XYZ mixed with UVW in a cycle block are
//! refused by facts of the control (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Report, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const ALL: [&str; 4] = [LINUXCNC, PATHPILOT, "haas-ngc-mill", "fanuc-0if-mc"];

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}"), &b, None).expect("check")
}

/// `(line of the body, check)` of each finding.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    let hit = r.findings.iter();
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

/// A cycle run: the cycle block, a second hole, and G80.
fn run(cycle: &str, second: &str) -> String {
    format!("{cycle}\n{second}\nG80\n")
}

#[test]
fn good_cycles_give_no_finding() {
    for control in ALL {
        let body = run("G82 X1 Y1 Z-2 R1 P0.5 F100", "X2 Y2");
        assert_eq!(found(control, &body), [], "{control}");
    }
    for control in [LINUXCNC, PATHPILOT] {
        let body = run("G91 G81 X1 Y1 Z-2 R1 F100 L3", "G90 X2 Y2");
        assert_eq!(found(control, &body), [], "{control}");
    }
}

#[test]
fn a_repeat_count_that_is_not_a_positive_integer_is_refused() {
    for l in ["L0", "L-1", "L1.5"] {
        let first = run(&format!("G81 X1 Y1 Z-2 R1 F100 {l}"), "X2 Y2");
        let second = run("G81 X1 Y1 Z-2 R1 F100", &format!("X2 Y2 {l}"));
        for control in [LINUXCNC, PATHPILOT] {
            assert_eq!(found(control, &first), [(1, "cycle-repeat-count")], "{l}");
            assert_eq!(found(control, &second), [(2, "cycle-repeat-count")], "{l}");
        }
        // Haas and FANUC have no fact for it.
        for control in &ALL[2..] {
            assert_eq!(found(control, &first), [], "{control} {l}");
        }
    }
    let r = after_head(LINUXCNC, &run("G81 X1 Y1 Z-2 R1 F100 L0", "X2"));
    let f = r.findings.first().expect("a finding");
    assert_eq!(f.message, "G81 repeat count L0 is not a positive integer");
    let cite = format!("{:?}", f.cite);
    assert!(cite.contains("L is not a positive integer"), "{cite}");
}

#[test]
fn a_negative_dwell_is_refused_in_the_cycles_that_need_it() {
    for code in ["G82", "G86", "G88", "G89"] {
        let body = run(&format!("{code} X1 Y1 Z-2 R1 P-0.5 F100"), "X2 Y2");
        for control in [LINUXCNC, PATHPILOT] {
            let hits = found(control, &body);
            assert!(
                hits.contains(&(1, "cycle-dwell-negative")),
                "{control} {code}"
            );
        }
        for control in &ALL[2..] {
            let hits = found(control, &body);
            assert!(!hits.contains(&(1, "cycle-dwell-negative")), "{control}");
        }
    }
    // A later block of the run with its own P.
    let later = run("G82 X1 Y1 Z-2 R1 P0.5 F100", "X2 Y2 P-1");
    assert_eq!(found(LINUXCNC, &later), [(2, "cycle-dwell-negative")]);
    // G81 does not need P; a dwell block (G4) in the run is not a cycle block.
    let g81 = run("G81 X1 Y1 Z-2 R1 F100 P-1", "X2 Y2");
    assert_eq!(found(LINUXCNC, &g81), []);
    let dwell = run("G82 X1 Y1 Z-2 R1 P0.5 F100", "G4 P-1");
    assert!(!found(PATHPILOT, &dwell).contains(&(2, "cycle-dwell-negative")));
    let r = after_head(PATHPILOT, &run("G89 X1 Y1 Z-2 R1 P-2 F100", "X2"));
    let f = r.findings.first().expect("a finding");
    assert_eq!(f.message, "G89 dwell P-2 is negative");
}

#[test]
fn rotary_and_uvw_words_in_a_cycle_are_refused_on_linuxcnc() {
    let rotary = run("G81 X1 Y1 Z-2 R1 F100 A90", "X2 Y2");
    assert_eq!(found(LINUXCNC, &rotary), [(1, "cycle-rotary-axis")]);
    // A block with only a rotary word in the run is a cycle block too.
    let alone = run("G81 X1 Y1 Z-2 R1 F100", "B45");
    assert_eq!(found(LINUXCNC, &alone), [(2, "cycle-rotary-axis")]);
    let mixed = run("G81 X1 V1 Z-2 R1 F100", "X2 Y2");
    assert_eq!(found(LINUXCNC, &mixed), [(1, "cycle-mixed-axes")]);
    let r = after_head(LINUXCNC, &mixed);
    let f = r.findings.first().expect("a finding");
    assert_eq!(f.message, "G81 mixes X, Z with V in one block");
    // PathPilot lists A among its cycle words, so it has no rule; Haas and FANUC have no fact.
    for control in &ALL[1..] {
        assert_eq!(found(control, &rotary), [], "{control}");
        assert_eq!(found(control, &mixed), [], "{control}");
    }
    // After G80 the words belong to no cycle.
    let after = "G81 X1 Y1 Z-2 R1 F100\nG80\nG0 A90\n";
    assert_eq!(found(LINUXCNC, after), []);
}
