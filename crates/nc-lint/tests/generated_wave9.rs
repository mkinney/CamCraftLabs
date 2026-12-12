//! The generated rule sets of CamCraftLabs#445 (wave 9): one good and one bad sample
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

const MILL: &str = "G17 G90 G21 G54\nT1 M6\nS3000 M3\nG00 X-10. Y0.\nG01 Z-5. F200.\n\
    G02 X10. Y0. I10.\nG40 G00 Z50.\nM30\n";

#[test]
fn allen_br9_series() {
    let good = "G17 G90 G21 G54\nT1 M6\nS3000 M3\nG00 X-10. Y0.\nG43 H1 Z50.\nG01 Z-5. F200.\n\
        G02 X10. Y0. I10.\nG40 G00 Z50.\nM98 P2000\nM30\n";
    good_and_bad(
        "allen-bradley-9series",
        good,
        "M98 P2000",
        "M98",
        "ALLEN-BRADLEY-9SERIES-03",
    );
}

#[test]
fn brother_tc31a() {
    let good = "G17 G90 G54\nT1 M6\nS3000 M3\nG00 X-10. Y0.\nG43 H1 Z50.\nG01 Z-5. F200.\n\
        G02 X10. Y0. R10.\nG40 G00 Z50.\nG68 R45.\nG69\nM30\n";
    good_and_bad(
        "brother-tc31a",
        good,
        "G68 R45.",
        "G68 X0 Y0",
        "BROTHER-TC31A-11",
    );
}

#[test]
fn brother_tc32b() {
    let good = "G17 G90 G54\nT1 M6\nS3000 M3\nG00 X-10. Y0.\nG43 H1 Z50.\nG01 Z-5. F200.\n\
        G02 X10. Y0. R10.\nG40 G00 Z50.\nG68 R45.\nG69\nM30\n";
    good_and_bad(
        "brother-tc32b",
        good,
        "G68 R45.",
        "G68 X0 Y0",
        "BROTHER-TC32B-02",
    );
}

#[test]
fn beckhoff_twincat_cnc() {
    let good = "G17 G90 G71 G54\nG00 X100. Y50.\nG01 Z-5. F200.\nG02 X110. Y50. I10.\n\
        G04 P2.5\nM30\n";
    good_and_bad(
        "beckhoff-twincat-cnc",
        good,
        "G04 P2.5",
        "G04 G90",
        "BECKHOFF-TWINCAT-CNC-05",
    );
}

#[test]
fn anilam_5000m() {
    let good = "G21\nG00 X100. Y50.\nG01 Z-5. F200.\nG76 D8.\nM30\n";
    good_and_bad(
        "anilam-5000m",
        good,
        "G01 Z-5. F200.",
        "G01 Z-5.",
        "ANILAM-5000M-01",
    );
}

#[test]
fn anilam_6000m() {
    let good = "G21\nG00 X100. Y50.\nF200.\nG01 Z-5.\nG41 D1\nG40\nM30\n";
    good_and_bad("anilam-6000m", good, "G40", "G18", "ANILAM-6000M-02");
}

#[test]
fn anilam_4200t() {
    let good = "G21\nG00 X100. Z2.\nF200.\nG01 Z-5.\nG53 O1\nG85 Z-20.\nM30\n";
    good_and_bad(
        "anilam-4200t",
        good,
        "G85 Z-20.",
        "G85 Z-20. V-20.",
        "ANILAM-4200T-03",
    );
}

#[test]
fn bosch_cc100m() {
    let good = "G17 G90 G94 G54\nG00 X100. Y50.\nF200.\nG02 X110. Y50. I10.\nG04 P2.5\n\
        G22\nM30\n";
    good_and_bad("bosch-cc100m", good, "G22", "G22 G90", "BOSCH-CC100M-09");
}

/// Each cycle or scaling code that the 5000M refuses under compensation is found.
#[test]
fn anilam_5000m_refuses_its_cycles_under_compensation() {
    for code in ["G5", "G6", "G49", "M700", "M701"] {
        let with = |comp: &str| format!("F200.\n{comp}\nG01 X5.\n{code} X1. Y1.\nG40\nM30\n");
        assert_eq!(findings("anilam-5000m", &with("G40")), [], "{code}");
        assert_eq!(
            findings("anilam-5000m", &with("G41 D1")),
            [(4, "ANILAM-5000M-09".to_string())],
            "{code}"
        );
    }
}

/// G24 must be alone in its block, like G22 and G23.
#[test]
fn bosch_cc100m_jump_is_alone_in_its_block() {
    let good = "G17 G90 G94 G54\nG00 X100. Y50.\nG24 P1\nM30\n";
    good_and_bad(
        "bosch-cc100m",
        good,
        "G24 P1",
        "G24 P1 G90",
        "BOSCH-CC100M-09",
    );
}

const WITH_A_SET: [&str; 8] = [
    "allen-bradley-9series",
    "brother-tc31a",
    "brother-tc32b",
    "beckhoff-twincat-cnc",
    "anilam-5000m",
    "anilam-6000m",
    "anilam-4200t",
    "bosch-cc100m",
];

#[test]
fn the_shared_programs_stay_clean() {
    for control in WITH_A_SET {
        assert_eq!(findings(control, MILL), [], "{control}");
    }
}

/// The ten controls of the issue: eight have a built-in set, two are skipped with a reason
/// in the decision file. The reason for `agie-agievision` is that it exports no facts.
#[test]
fn every_control_of_the_issue_has_a_set_or_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    for control in WITH_A_SET {
        assert!(nc_lint::builtin::CONTROLS.contains(&control), "{control}");
    }
    let decision = read("docs/decisions/445-nclint-wave9.md");
    for (control, reason) in [
        ("agie-agievision", "0 exported facts"),
        ("anilam-3000m", "conversational cycle blocks"),
    ] {
        assert!(!nc_lint::builtin::CONTROLS.contains(&control), "{control}");
        let skip = format!("- `{control}`: ");
        let line = decision.lines().find(|l| l.starts_with(&skip)).unwrap();
        assert!(line.contains(reason), "{control}: {line}");
    }
    assert!(
        !root.join("data/ncfacts/agie-agievision.jsonl").exists(),
        "agie-agievision has facts now: it needs a set or a new reason"
    );
    // The audit row starts: control, extracted, verified, exported.
    let audit = read("docs/ncfacts-audit/batch-1.md");
    assert!(audit.contains("\n| agie-agievision | 249 | 201 | 0 |"));
}
