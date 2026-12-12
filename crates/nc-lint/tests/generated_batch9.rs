//! The rule sets of CamCraftLabs#363 for Fadal CNC 88, Fanuc 16i/18i-MB and Fanuc 21i-MB,
//! from the claims of ncfacts batch 9: one good and one bad sample program for each, our
//! own programs. Both engines lint them: the good program gives no finding at all, and the
//! bad line gives exactly the named finding. (`generated.rs` runs the clean and the faulty
//! program of every single rule.)

use std::path::Path;

/// `(line, rule id)` of each finding, the same in this engine and the fold-in crate.
fn findings(control: &str, program: &str) -> Vec<(usize, String)> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../rules/generated/{control}.toml"));
    let labs = nc_lint::RuleSet::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    let foldin = camcraft_nclint::RuleSet::builtin(control).unwrap();
    let a: Vec<_> = nc_lint::lint(program, &labs)
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect();
    let b: Vec<_> = camcraft_nclint::lint(program, &foldin)
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect();
    assert_eq!(a, b, "{control}: the engines differ");
    a
}

const FANUC: &str = "%\nO0001\nN10 G21 G17 G40 G49 G80 G90\nN20 T1 M06\nN30 G54 G00 X0. Y0.\n\
    N40 G43 H1 Z50. S3000 M03\nN50 M08\nN60 G01 Z-2. F200.\nN70 G41 D1 G01 X10.\n\
    N80 G03 X20. Y10. I0. J10.\nN90 G40 G01 X30.\nN100 G00 Z50.\nN110 G98 G83 X5. Y5. Z-9. R2. Q3. F80.\n\
    N120 G80\nN130 M09\nN140 M05\nN150 G91 G28 Z0.\nN160 M30\n%\n";

const FADAL: &str = "%\nO100\nN1 G0 G17 G40 G80 G90\nN2 T1 M6\nN3 S3000 M3\nN4 G54 X0 Y0\n\
    N5 H1 Z2. M8\nN6 G1 Z-.1 F20.\nN7 G41 D1 X1.\nN8 G3 X2. Y1. I0 J1.\nN9 G1 G40 X3.\n\
    N10 G0 Z2.\nN11 G81 X1. Y1. Z-.5 R0+.1 F10.\nN12 G80\nN13 M5 M9\nN14 G28\nN15 M30\n%\n";

/// Lints `good`, then `good` with its line `from` replaced by `to`: only that line is
/// found, by `rule`.
fn good_and_bad(control: &str, good: &str, from: &str, to: &str, rule: &str) {
    assert_eq!(findings(control, good), [], "{control}: the good program");
    let at: Vec<usize> = (1..)
        .zip(good.lines())
        .filter(|(_, l)| *l == from)
        .map(|(n, _)| n)
        .collect();
    assert_eq!(at.len(), 1, "{control}: `{from}` is not one line");
    let bad = good.replace(&format!("{from}\n"), &format!("{to}\n"));
    assert_eq!(
        findings(control, &bad),
        [(at[0], rule.to_string())],
        "{control}: the bad program"
    );
}

#[test]
fn fadal_cnc88_lints_a_good_and_a_bad_program() {
    let (from, to) = ("N2 T1 M6", "N2 T1 M6 M8");
    good_and_bad("fadal-cnc88", FADAL, from, to, "FADAL-CNC88-11");
}

#[test]
fn fanuc_16i_18i_mb_lints_a_good_and_a_bad_program() {
    let (from, to) = ("N160 M30", "N160 M05 M30");
    good_and_bad("fanuc-16i-18i-mb", FANUC, from, to, "FANUC-16I-18I-MB-01");
}

#[test]
fn fanuc_21i_mb_lints_a_good_and_a_bad_program() {
    let (from, to) = ("N160 M30", "N160 M05 M30");
    good_and_bad("fanuc-21i-mb", FANUC, from, to, "FANUC-21I-MB-01");
}

/// The limits that the specs keep on purpose: none of these is a finding.
#[test]
fn programs_that_must_stay_clean() {
    for (control, program) in [
        // Two codes of one group: the last one wins on this control family.
        ("fanuc-16i-18i-mb", "G00 G01 X1. F100.\nM30\n"),
        ("fanuc-21i-mb", "G00 G01 X1. F100.\nM30\n"),
        // An M code after the move (M-60), and one with a decimal (M94.1).
        ("fadal-cnc88", "M-60\nM94.1 P5.\nM30\n"),
        // The spindle may start in the tool change block; G8 alone may be in effect.
        (
            "fadal-cnc88",
            "T1 M6 M3\nG8\nG41 G1 X1. F10.\nG40 X2.\nM30\n",
        ),
        // Compensation is off again before the codes that need it off.
        (
            "fadal-cnc88",
            "G41 G1 X1. F10.\nG40 X2.\nG92 X0\nG68 X0 Y0 R0+30.\nG69\nM30\n",
        ),
        (
            "fanuc-16i-18i-mb",
            "G41 D1 G01 X1. F100.\nG40 X2.\nG51 X0. Y0. P2000\nG50\nM30\n",
        ),
    ] {
        assert_eq!(findings(control, program), [], "{control}\n{program}");
    }
}
