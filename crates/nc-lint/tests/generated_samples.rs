//! One good and one bad sample program for each generated set of CamCraftLabs#363 that
//! `generated_batch9.rs` does not cover: our own programs. The good program gives no finding
//! at all, and the bad one fires the named rule.

use std::path::Path;

use nc_lint::{RuleSet, lint};

fn good_and_bad(control: &str, good: &str, bad: &str, rule: &str) {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../rules/generated/{control}.toml"));
    let set = RuleSet::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    let found = lint(good, &set);
    assert!(
        found.is_empty(),
        "{control}: the good program gives {found:?}"
    );
    let found = lint(bad, &set);
    assert!(
        found.iter().any(|f| f.rule == rule),
        "{control}: {rule} does not fire on the bad program: {found:?}"
    );
}

#[test]
fn mach3_lints_a_good_and_a_bad_program() {
    let good = "%\nG90 G17 G40 G49\nT1 M6\nG0 X0 Y0\nS1500 M3\n\
                G83 X1. Y1. Z-0.5 R0.1 Q0.1 F5.\nG80\nM5\nM30\n%\n";
    good_and_bad("mach3", good, &good.replace(" Q0.1", ""), "MACH3-06");
}

#[test]
fn mach4_lints_a_good_and_a_bad_program() {
    let good = "G90 G54\nG0 X0 Y0\nG4 P0.5\nM30\n";
    good_and_bad("mach4", good, &good.replace("G4 P0.5", "G4"), "MACH4-01");
}

#[test]
fn linuxcnc_lints_a_good_and_a_bad_program() {
    let good = "G21 G90\nG0 X0 Y0\nG1 X10. F100.\nM30\n";
    good_and_bad("linuxcnc", good, &good.replace(" F100.", ""), "LINUXCNC-01");
}

#[test]
fn centroid_cnc12_lints_a_good_and_a_bad_program() {
    let good = "G90 G17\nT1 M6\nM3 S1500\nG83 X1. Y1. Z-0.5 R0.1 Q0.1 F5.\nG80\nM5\nM30\n";
    let bad = good.replace("M3 S1500", "M3 M8 S1500");
    good_and_bad("centroid-cnc12", good, &bad, "CENTROID-CNC12-01");
}

#[test]
fn haas_ngc_lathe_lints_a_good_and_a_bad_program() {
    let good = "G97 S500 M03\nG00 X1. Z0.1\nG71 P10 Q20 U0.01 W0.005 D0.05 F0.01\n\
                N10 G01 X0.5\nN20 Z-1.\nG70 P10 Q20\nM30\n";
    let bad = good.replace("G71 P10 ", "G71 ");
    good_and_bad("haas-ngc-lathe", good, &bad, "HAAS-NGC-LATHE-06");
}

#[test]
fn brother_speedio_lints_a_good_and_a_bad_program() {
    let good = "G90 G17 G40 G49\nG54\nT1 M06\nG00 X0. Y0.\nM03 S3000 M08\nG01 X10. F500.\nM30\n";
    let bad = good.replace("M03 S3000 M08", "M03 M05 S3000");
    good_and_bad("brother-speedio", good, &bad, "BROTHER-SPEEDIO-03");
}

#[test]
fn yasnac_lx3_lints_a_good_and_a_bad_program() {
    let good = "G50 X100. Z100.\nG00 T0101\nG97 S500 M03\nG00 X60. Z2.\n\
                G73 P10 Q20 I5. K2. U0.5 W0.1 D3 F0.2\nN10 G00 X30.\nN20 G01 Z-20.\n\
                G70 P10 Q20\nM30\n";
    good_and_bad(
        "yasnac-lx3",
        good,
        &good.replace(" I5. K2.", ""),
        "YASNAC-LX3-09",
    );
}
