//! The generated rule sets of CamCraftLabs#443 (wave 8): one good and one bad sample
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

const SIEMENS_MILL: &str = "N10 G17 G90 G94 G54 G40\nN20 T4 D1 M6\nN30 S3000 M3 M8\n\
    N40 G0 X-10 Y0 Z2\nN50 G1 Z-2 F200\nN60 G1 G41 NORM X0 Y0 F300\nN70 G2 X10 Y0 I5 J0\n\
    N80 G1 X20 CHF=2\nN90 G1 G40 X30 Y0\nN100 G4 F1\nN110 MSG(\"done\")\nN120 G0 Z50 M5 M9\n\
    N130 M30\n";

#[test]
fn sinumerik_808d_mill() {
    let id = "SINUMERIK-808D-MILL-02";
    good_and_bad(
        "sinumerik-808d-mill",
        SIEMENS_MILL,
        "N100 G4 F1",
        "N100 G4",
        id,
    );
}

#[test]
fn sinumerik_828d_mill() {
    let (from, to) = ("N60 G1 G41 NORM X0 Y0 F300", "N60 G1 G41 NORM F300");
    good_and_bad(
        "sinumerik-828d-mill",
        SIEMENS_MILL,
        from,
        to,
        "SINUMERIK-828D-MILL-03",
    );
}

#[test]
fn sinumerik_one() {
    let (from, to) = ("N20 T4 D1 M6", "N20 T4 T5 D1 M6");
    good_and_bad("sinumerik-one", SIEMENS_MILL, from, to, "SINUMERIK-ONE-15");
}

#[test]
fn sinumerik_808d_turn() {
    let good = "N10 G18 G90 G95 G54 G40\nN20 T1 D1\nN30 G96 S200 LIMS=2500 M4 M8\n\
        N40 G0 X42 Z2\nN50 G1 G42 X40 Z0 F0.2\nN60 G1 Z-30\nN70 G1 G40 X50\nN80 G97 S500 M3\n\
        N90 G0 X20 Z3\nN100 G34 Z-30 K2 F0.1\nN110 G0 X60\nN120 G4 S30\nN130 M30\n";
    let (from, to) = ("N100 G34 Z-30 K2 F0.1", "N100 G34 Z-30 F0.1");
    good_and_bad(
        "sinumerik-808d-turn",
        good,
        from,
        to,
        "SINUMERIK-808D-TURN-07",
    );
}

#[test]
fn sodick_edm() {
    let good = "(PUNCH)\nG90\nG92 X0 Y0\nG29\nT94\nT84\nC001\nG42 H001\nG51 A0.5\nG01 X0.5 Y0\n\
        G01 Y1.0 R0.05\nG02 X1.0 Y1.5 I0.5 J0\nG01 X2.0\nG50\nG40 G01 Y2.0\nM98 P0010 L2\n\
        T85\nM02\n";
    good_and_bad("sodick-edm", good, "G51 A0.5", "G51", "SODICK-EDM-01");
}

#[test]
fn uccnc() {
    let good = "(POCKET)\nG90 G17 G40 G49 G80 G54\nT1 M6\nG0 G43 H1 Z10\nM3 S12000\nG31 Z-5 F50\n\
        G4 P500\nG1 X10 Y0 F600\nG3 X0 Y10 R10\nG93\nG1 X5 F20\nX6 F20\nG94\nG0 Z20\n\
        M98 P100 L2\nM5\nM30\n";
    good_and_bad("uccnc", good, "G31 Z-5 F50", "G31 X1 Z-5 F50", "UCCNC-03");
}

#[test]
fn winpcnc() {
    let good = "G90 G17\nT1 M6\nS12000 M3\nG00 X0 Y0 Z5\nG81 X5 Y5 Z-3 R2\nG80\nG04 F2\n\
        G01 Z-1 F10\nG02 X10 Y0 R5\nG03 X0 Y0 I-5 J0\nL5\nM05\nM30\nG98 L5\nG00 X1\nG98 L0\n";
    good_and_bad("winpcnc", good, "G04 F2", "G04 P2", "WINPCNC-01");
}

/// Compensation and a plane other than G17 conflict in either order, and one fault gives
/// one finding (review of PR #466).
#[test]
fn uccnc_compensation_outside_the_xy_plane_is_found_in_both_orders() {
    for comp in ["G41", "G42"] {
        for plane in ["G18", "G19"] {
            for (program, line, rule) in [
                (
                    format!("{plane}\n{comp} D1\nG1 X1 F100\nM30\n"),
                    2,
                    "UCCNC-10",
                ),
                (
                    format!("{comp} D1\nG1 X1 F100\n{plane}\nM30\n"),
                    3,
                    "UCCNC-06",
                ),
                (
                    format!("{plane} {comp} D1\nG1 X1 F100\nM30\n"),
                    1,
                    "UCCNC-06",
                ),
                (format!("{plane}\n{plane} {comp} D1\nM30\n"), 2, "UCCNC-06"),
            ] {
                let want = [(line, rule.to_string())];
                assert_eq!(findings("uccnc", &program), want, "{program}");
            }
            for program in [
                format!("{plane}\nG17\n{comp} D1\nG1 X1 F100\nM30\n"),
                format!("{plane}\nG17 {comp} D1\nG1 X1 F100\nM30\n"),
                format!("{comp} D1\nG1 X1 F100\nG40\n{plane}\nM30\n"),
            ] {
                assert_eq!(findings("uccnc", &program), [], "{program}");
            }
        }
    }
}

/// In G93 only a G1, G2 or G3 move needs its own F. The axis words of an offset, a scale,
/// a reference return or a probing move are not such a move (review of PR #466); a modal
/// move, a G53 move and a block that writes G1 are.
#[test]
fn inverse_time_needs_f_on_feed_moves_only() {
    for (control, rule) in [("uccnc", "UCCNC-05"), ("linuxcnc", "LINUXCNC-19")] {
        let found = |block: &str| {
            let program = format!("G21 G90 G17\nG0 X0 Y0\nG93\nG1 X1 F10\n{block}\nG94\nM30\n");
            findings(control, &program)
                .into_iter()
                .filter(|(_, r)| r == rule)
                .map(|(line, _)| line)
                .collect::<Vec<_>>()
        };
        for block in [
            "G92 X0",
            "G52 X1",
            "G51 X2",
            "G28 X0",
            "G30 X0",
            "G10 L2 P1 X0",
            "G31 X5",
            "G38.2 X5",
        ] {
            assert_eq!(found(block), [0usize; 0], "{control}: {block}");
        }
        for block in ["X2", "G53 X2", "G1 X2", "G1 G53 X2", "G2 X2 Y0 R5"] {
            assert_eq!(found(block), [5], "{control}: {block}");
        }
    }
}

/// The limits that the specs keep on purpose: none of these is a finding.
#[test]
fn programs_that_must_stay_clean() {
    for (control, program) in [
        // A safe start line holds G40 with no axis, and T0 and D0 are valid.
        ("sinumerik-808d-mill", "G17 G40 G90\nT0\nD0\nM30\n"),
        ("sinumerik-828d-mill", "G17 G40 G90\nM30\n"),
        // G9 and G53 are in groups of their own on the other Siemens controls.
        ("sinumerik-828d-mill", "G54 G53 G0 Z0\nG60 G9 X1\nM30\n"),
        // A repeated G17 is no plane change; machine axes with `=` are not read.
        (
            "sinumerik-one",
            "T1 D1\nG1 G41 X1 F100\nG17 X2\nG40 X3\nG74 X1=0\nM30\n",
        ),
        // G80 gives back the earlier motion mode.
        ("uccnc", "G0 G80 Z5\nM30\n"),
    ] {
        assert_eq!(findings(control, program), [], "{control}\n{program}");
    }
}
