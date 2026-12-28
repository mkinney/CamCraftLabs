//! The axis word of G10 L10, L11 and L20 (LinuxCNC Documentation 2.9.7, pp. 943 and 944), the words
//! of the Haas cycles (Haas 96-8210, pp. 405, 407, 433 and 447) and how many calls stand inside each
//! other (LinuxCNC, p. 990; Tormach Programming 1100MX, p. 26). Our own programs. CamCraftLabs#663.

mod fragment;

use std::fmt::Write;
use std::time::{Duration, Instant};

use camcraft_postcheck::{Binding, OFault, Rule, Severity};
use fragment::check;

const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const HAAS: &str = "haas-ngc-mill";

/// `(line, severity, message)` of the findings whose message has `part`.
fn found(control: &str, program: &str, part: &str) -> Vec<(usize, Severity, String)> {
    let b = Binding::builtin(control).expect("binding");
    let r = check(program, &b, None).expect("check");
    r.findings
        .into_iter()
        .filter(|f| f.message.contains(part))
        .map(|f| (f.line, f.severity, f.message))
        .collect()
}

/// The messages about a missing word.
fn missing(control: &str, program: &str) -> Vec<(usize, String)> {
    let hits = found(control, program, "with no");
    let ours = |m: &str| m.ends_with("axis word") || m.ends_with("Z word") || m.ends_with("Q word");
    hits.into_iter()
        .filter(|h| ours(&h.2))
        .map(|(line, severity, message)| {
            assert_eq!(severity, Severity::Warning, "{message}");
            (line, message)
        })
        .collect()
}

#[test]
fn g10_l10_l11_and_l20_need_an_axis_word() {
    let g10 = |block: &str| found(LINUXCNC, &format!("{block}\n"), "with no axis word");
    // rs274 refuses the first two and takes the third (harness/postcheck-rs274/needed-words).
    for (l, severity) in [
        ("L10", Severity::Error),
        ("L11", Severity::Error),
        ("L20", Severity::Warning),
    ] {
        let bare = format!("G10 {l} P1\n");
        let want = vec![(1, severity, format!("G10 {l} with no axis word"))];
        assert_eq!(g10(&format!("G10 {l} P1")), want);
        // The other values of a tool are something to set too. L20 has none.
        for other in ["R2", "I10", "J20", "Q1"] {
            let block = format!("G10 {l} P1 {other}");
            let want = if l == "L20" { want.clone() } else { vec![] };
            assert_eq!(g10(&block), want, "{block}");
        }
        for axis in ["X", "Y", "Z", "A", "B", "C", "U", "V", "W"] {
            assert_eq!(g10(&format!("G10 {l} P1 {axis}0")), []);
        }
        // No fact of these controls asks for one.
        for control in [PATHPILOT, HAAS, "fanuc-0if-mc"] {
            assert_eq!(missing(control, &bare), [], "{control}");
        }
    }
    // The other L numbers, no L, and values that are not read.
    for other in [
        "G10 L1 P1 R2",
        "G10 L2 P1 R20",
        "G10 P1",
        "G10 L#1 P1",
        "G10 L20 P#1",
    ] {
        assert_eq!(g10(other), [], "{other}");
    }
}

#[test]
fn the_haas_cycles_of_g74_g76_and_g77_need_a_depth() {
    for code in ["G74", "G76", "G77"] {
        let want = |line| vec![(line, format!("{code} with no Z word"))];
        let bare = format!("{code} X1. Y1. R0.1 F10.");
        assert_eq!(missing(HAAS, &format!("{bare}\n")), want(1));
        assert_eq!(missing(HAAS, &format!("G0 X0\n{bare}\n")), want(2));
        let first = format!("{code} X1. Y1. Z-1. R0.1 F10.\n");
        assert_eq!(missing(HAAS, &first), []);
        // The depth can come from the block before, also from one of another cycle.
        assert_eq!(missing(HAAS, &format!("{first}{code} X2.\n")), []);
        assert_eq!(
            missing(HAAS, &format!("G81 Z-1. R0.1 F10.\n{code} X2.\n")),
            []
        );
        // G80 and G0 end the cycle, and its words with it.
        for end in ["G80", "G0 X0"] {
            let program = format!("{first}{end}\n{bare}\n");
            assert_eq!(missing(HAAS, &program), want(3), "{end}");
        }
        // A code alone: its words can come in the next block.
        assert_eq!(missing(HAAS, &format!("{code}\nX1. Z-1. F10.\n")), []);
        // In G18 and G19 the depth is not Z, also with the plane code in the block of the cycle.
        for plane in ["G18", "G19"] {
            for program in [
                format!("{plane}\n{bare}\n"),
                format!("G17\n{plane} {bare}\n"),
                format!("G17\n{bare} {plane}\n"),
            ] {
                assert_eq!(missing(HAAS, &program), [], "{program}");
            }
            // Back in G17 it is Z.
            for program in [
                format!("{plane}\nG17 {bare}\n"),
                format!("{plane}\n{bare} G17\n"),
            ] {
                assert_eq!(missing(HAAS, &program), want(2), "{program}");
            }
        }
        for control in [LINUXCNC, PATHPILOT, "fanuc-0if-mc"] {
            assert_eq!(missing(control, &format!("{bare}\n")), [], "{control}");
        }
    }
}

#[test]
fn a_haas_pocket_needs_its_depth_and_its_step() {
    let whole = "G150 P100 X0 Y0 Z-1. Q0.5 R0.1 I0.3 F10. D1\n";
    assert_eq!(missing(HAAS, whole), []);
    // The start point can be the place where the tool is.
    assert_eq!(missing(HAAS, &whole.replace("X0 Y0 ", "")), []);
    let no_z = missing(HAAS, &whole.replace("Z-1. ", ""));
    assert_eq!(no_z, [(1, "G150 with no Z word".to_string())]);
    let no_q = missing(HAAS, &whole.replace("Q0.5 ", ""));
    assert_eq!(no_q, [(1, "G150 with no Q word".to_string())]);
}

#[test]
fn a_haas_tap_along_any_line_needs_an_axis_word() {
    for code in ["G174", "G184"] {
        let bare = missing(HAAS, &format!("{code} F20.\n"));
        assert_eq!(bare, [(1, format!("{code} with no axis word"))]);
        for good in ["X1. Y1. Z-1.", "X1.", "Z-1."] {
            assert_eq!(missing(HAAS, &format!("{code} {good} F20.\n")), []);
        }
    }
}

/// Subroutines `o1` to `o<n>`, each with a call of the next one, and the main program `main`.
fn chain(n: usize, main: &str) -> String {
    let mut out = String::new();
    for k in (1..=n).rev() {
        let call = if k == n {
            "G4 P1".to_string()
        } else {
            format!("o{} call", k + 1)
        };
        writeln!(out, "o{k} sub\n{call}\no{k} endsub").expect("write");
    }
    out + main + "\nM30\n"
}

fn deep(control: &str, program: &str) -> Vec<(usize, Severity, String)> {
    found(control, program, "inside each other")
}

#[test]
fn the_tenth_call_inside_each_other_is_too_deep() {
    for (control, severity) in [(LINUXCNC, Severity::Error), (PATHPILOT, Severity::Warning)] {
        assert_eq!(deep(control, &chain(9, "o1 call\no1 call")), []);
        let text = "o10 call: 10 calls inside each other".to_string();
        // One finding, at the call of o10 in o9.
        let got = deep(control, &chain(10, "o1 call\no1 call"));
        assert_eq!(got, [(5, severity, text)]);
        assert_eq!(deep(control, &chain(10, "o2 call")), []);
        // Nothing calls the chain.
        assert_eq!(deep(control, &chain(12, "G4 P1")), []);
    }
    for control in [HAAS, "fanuc-0if-mc"] {
        assert_eq!(deep(control, &chain(12, "o1 call")), [], "{control}");
    }
}

/// The LinuxCNC binding with another depth in its rule for calls that are too deep.
fn with_depth(depth: Option<usize>) -> Binding {
    let mut b = Binding::builtin(LINUXCNC).expect("binding");
    let mut changed = 0;
    for rule in &mut b.rules {
        if let Rule::OWords { form, .. } = rule
            && form.fault == OFault::TooDeep
        {
            form.depth = depth;
            changed += 1;
        }
    }
    assert_eq!(changed, 1);
    b
}

#[test]
fn a_binding_with_a_depth_out_of_range_is_refused() {
    let short = chain(2, "o1 call");
    for depth in [None, Some(0), Some(101), Some(usize::MAX)] {
        let made = with_depth(depth);
        // Made in Rust, and read from JSON.
        let read = Binding::from_json(&serde_json::to_string(&made).expect("JSON")).expect("read");
        for b in [made, read] {
            let error = check(&short, &b, None).expect_err("depth").to_string();
            assert!(error.contains("depth"), "{error}");
        }
    }
    // Without the limit, a chain this long uses up the stack.
    let long = chain(20_000, "o1 call");
    assert!(check(&long, &with_depth(Some(usize::MAX)), None).is_err());
    let r = check(&long, &with_depth(Some(100)), None).expect("check");
    let deep =
        |f: &&camcraft_postcheck::Finding| f.message == "o100 call: 100 calls inside each other";
    assert_eq!(r.findings.iter().filter(deep).count(), 1);
}

#[test]
fn a_subroutine_in_another_file_counts_as_a_call() {
    let program = chain(9, "o1 call").replace("G4 P1", "o<other_file> call");
    assert_eq!(deep(LINUXCNC, &program).len(), 1);
    let program = chain(8, "o1 call").replace("G4 P1", "o<other_file> call");
    assert_eq!(deep(LINUXCNC, &program), []);
}

#[test]
fn a_subroutine_that_always_calls_itself_is_too_deep() {
    let program = "o1 sub\nG4 P1\no1 call\no1 endsub\no1 call\nM30\n";
    assert_eq!(deep(LINUXCNC, program).len(), 1);
    // A test before the call ends it.
    for guard in [
        "o2 if [#1 LE 0]\no1 return\no2 endif\no1 call [#1 - 1]",
        "o2 if [#1 GT 0]\no1 call [#1 - 1]\no2 endif",
        "o2 while [#1 GT 0]\no1 call [#1 - 1]\no2 endwhile",
        "o2 if [#1 LE 0]\nM30\no2 endif\no1 call [#1 - 1]",
    ] {
        let program = format!("o1 sub\n{guard}\no1 endsub\no1 call [3]\nM30\n");
        assert_eq!(deep(LINUXCNC, &program), [], "{guard}");
    }
}

#[test]
fn only_a_call_that_surely_runs_counts() {
    for main in [
        "o50 if [#1]\no1 call\no50 endif",
        "o50 repeat [#1]\no1 call\no50 endrepeat",
        "o50 do\no1 call\no50 while [#1]",
        "M30\no1 call",
        "M99\no1 call",
        "M#1\no1 call",
    ] {
        assert_eq!(deep(LINUXCNC, &chain(10, main)), [], "{main}");
    }
    // Below a branch or a loop that is closed the call runs.
    for main in [
        "o50 if [#1]\nG4 P1\no50 endif\no1 call",
        "o50 do\nG4 P1\no50 while [#1]\no1 call",
    ] {
        assert_eq!(deep(LINUXCNC, &chain(10, main)).len(), 1, "{main}");
    }
    // The program ends in a subroutine before the control comes to the call.
    let ended = "o60 sub\nM2\no60 endsub\no60 call\no1 call";
    assert_eq!(deep(LINUXCNC, &chain(10, ended)), []);
    // Which of two definitions runs is not certain.
    let twice = "o5 sub\nG4 P1\no5 endsub\no1 call";
    assert_eq!(deep(LINUXCNC, &chain(10, twice)), []);
}

#[test]
fn many_calls_are_read_in_a_short_time() {
    let start = Instant::now();
    // A chain far below the limit, and nine levels with 200 calls in each.
    assert_eq!(deep(LINUXCNC, &chain(20_000, "o1 call")).len(), 1);
    let mut wide = String::new();
    for k in (1..=9).rev() {
        let calls = format!("o{} call\n", k + 1).repeat(if k == 9 { 0 } else { 200 });
        write!(wide, "o{k} sub\n{calls}o{k} endsub\n").expect("write");
    }
    assert_eq!(deep(LINUXCNC, &format!("{wide}o1 call\nM30\n")), []);
    assert!(start.elapsed() < Duration::from_secs(30));
}
