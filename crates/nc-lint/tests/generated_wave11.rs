//! The generated rule sets of CamCraftLabs#447 (wave 11): one good and one bad sample
//! program for each control, our own programs. Both engines lint them: the good program
//! gives no finding at all, and the bad line gives exactly the named finding.
//! (`generated.rs` runs the clean and the faulty program of every single rule.)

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
fn fanuc_16i_18i_tb() {
    let good = "O0001\nG21\nG28 U0 W0\nT0101\nM03 S800\n\
        G00 X100. Z50.\nG01 Z-20. F0.2\nX80.\nG00 X100. Z50.\nM05\nM30\n";
    good_and_bad(
        "fanuc-16i-18i-tb",
        good,
        "M05",
        "M05 M30",
        "FANUC-16I-18I-TB-01",
    );
}

#[test]
fn fanuc_20_ta() {
    let good = "O0002\nG21\nG00 X100. Z50.\nG01 Z-20. F0.2\nX80.\n\
        G00 X100. Z50.\nM05\nM30\n";
    good_and_bad("fanuc-20-ta", good, "G21", "G21 G00 X50.", "FANUC-20-TA-07");
}

#[test]
fn fluidnc() {
    let good = "G21\nG90 G54 G17\nG0 X0 Y0\nG1 Z-1. F100.\nX10 Y0\nG0 Z2.\nM30\n";
    good_and_bad("fluidnc", good, "G0 X0 Y0", "G0 G1 X0 Y0", "FLUIDNC-01");
}
