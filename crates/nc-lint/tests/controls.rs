//! Seeded-fault tests for the Tormach PathPilot and LinuxCNC rule sets (facts
//! from the PathPilot mill knowledge base and the LinuxCNC 2.9.7 G-code docs):
//! one clean program per control, and for each rule one fault seeded into it.

use nc_lint::{RuleSet, lint};

const TORMACH: &str = include_str!("../../../rules/generated/tormach-pathpilot.toml");
const LINUXCNC: &str = include_str!("../../../rules/generated/linuxcnc.toml");

/// A clean mill program in the LinuxCNC / PathPilot dialect. Line numbers
/// below refer to it (1-based).
const BASE: &str = "\
(seeded-fault base)
G20 G17 G90 G91.1 G94 G40 G49 G80
G54
T4 M6
G43 H4
S1500 M3
G0 X0 Y0 Z1.
G1 Z-0.1 F10.
G1 X1. Y0
G2 X2. Y0 I0.5 J0
G41 D4 G1 X2.5 Y0.5
G1 X3. Y0.5
G40 G1 X3.5 Y0
G4 P0.5
G99
G73 X1. Y1. Z-0.5 R0.1 Q0.1 F5.
G83 X2. Y1. Z-0.5 R0.1 Q0.1 F5.
G80
G0 Z1.
G93
G1 X0 Y0 F20.
G94
G1 X1. F10.
G38.2 Z-1. F5.
G92 X0
G92.1
G28 X0
M5
M30
";

fn set(text: &str) -> RuleSet {
    match RuleSet::from_toml(text) {
        Ok(s) => s,
        Err(e) => panic!("{e}"),
    }
}

/// The program with line `line` replaced by `with` (which may hold several
/// lines; the fault is on its last line).
fn seed(line: usize, with: &str) -> String {
    BASE.lines()
        .enumerate()
        .map(|(i, l)| if i + 1 == line { with } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Each rule of `rules` fires at its seeded line, every rule has a fault, and
/// the base program is clean.
fn check_all(rules: &str, faults: &[(&str, usize, &str)]) {
    let set = set(rules);
    let clean = lint(BASE, &set);
    assert!(
        clean.is_empty(),
        "{}: base not clean: {clean:?}",
        set.control
    );
    for (id, line, with) in faults {
        let at = line + with.matches('\n').count();
        let found = lint(&seed(*line, with), &set);
        assert!(
            found.iter().any(|f| f.rule == *id && f.line == at),
            "{id} did not fire at line {at} on `{with}`: {found:?}"
        );
    }
    let mut tested: Vec<&str> = faults.iter().map(|f| f.0).collect();
    tested.sort_unstable();
    tested.dedup();
    let all: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(tested.len(), all.len(), "a rule without a seeded fault");
}

#[test]
fn tormach_pathpilot_each_rule_fires_on_its_fault() {
    check_all(
        TORMACH,
        &[
            ("TORMACH-PP-01", 8, "G1 Z-0.1"),
            ("TORMACH-PP-02", 19, "G0"),
            ("TORMACH-PP-03", 10, "G2 X1. Y0 R0.5"),
            ("TORMACH-PP-04", 10, "G2 X2. Y0"),
            ("TORMACH-PP-05", 14, "G4"),
            ("TORMACH-PP-06", 12, "G28 Z1."),
            ("TORMACH-PP-06", 12, "G30"),
            ("TORMACH-PP-06", 9, "G41 D4 G28 Z1."),
            ("TORMACH-PP-07", 12, "G42 D4 G1 X3. Y0.5"),
            ("TORMACH-PP-08", 5, "G43 H-1"),
            ("TORMACH-PP-08", 5, "G43 H1.5"),
            ("TORMACH-PP-09", 12, "G53 G0 Z0"),
            ("TORMACH-PP-09", 9, "G42 D4 G53 G0 Z0"),
            ("TORMACH-PP-10", 12, "G55"),
            ("TORMACH-PP-10", 9, "G41 D4 G56 G1 X1. Y0"),
            ("TORMACH-PP-11", 25, "G92"),
            ("TORMACH-PP-12", 21, "G1 X0 Y0"),
            ("TORMACH-PP-13", 12, "G81 X1. Y1. Z-0.5 R0.1 F5."),
            ("TORMACH-PP-13", 16, "G41 D4 G81 X1. Y1. Z-0.5 R0.1 F5."),
            ("TORMACH-PP-14", 16, "G93\nG73 X1. Y1. Z-0.5 R0.1 Q0.1 F5."),
            ("TORMACH-PP-14", 16, "G93 G73 X1. Y1. Z-0.5 R0.1 Q0.1 F5."),
            ("TORMACH-PP-15", 16, "G73 R0.1 Q0.1 F5."),
            ("TORMACH-PP-16", 16, "G73 X1. Y1. Z-0.5 Q0.1 F5."),
            ("TORMACH-PP-17", 16, "G73 X1. Y1. Z-0.5 R0.1 Q-0.1 F5."),
            ("TORMACH-PP-18", 19, "Z1."),
            ("TORMACH-PP-19", 17, "G83 X2. Y1. Z-0.5 R0.1 Q0 F5."),
            ("TORMACH-PP-20", 24, "G38.2 F5."),
            ("TORMACH-PP-21", 6, "S-1500 M3"),
            ("TORMACH-PP-22", 4, "T1001 M6"),
        ],
    );
}

#[test]
fn linuxcnc_each_rule_fires_on_its_fault() {
    check_all(
        LINUXCNC,
        &[
            ("LINUXCNC-01", 8, "G1 Z-0.1"),
            ("LINUXCNC-02", 8, "G2 X0 Y0 Z-0.1 I0.5 J0"),
            ("LINUXCNC-03", 10, "G2 X2. Y0"),
            ("LINUXCNC-04", 10, "G2 X1. Y0 R0.5"),
            ("LINUXCNC-05", 14, "G4"),
            ("LINUXCNC-06", 16, "G73 X1. Y1. Z-0.5 Q0.1 F5."),
            ("LINUXCNC-07", 16, "G73 X1. Y1. Z-0.5 R0.1 Q-0.1 F5."),
            ("LINUXCNC-08", 17, "G83 X2. Y1. Z-0.5 R0.1 F5."),
            ("LINUXCNC-09", 12, "G28"),
            ("LINUXCNC-09", 9, "G41 D4 G28"),
            ("LINUXCNC-10", 12, "G30"),
            ("LINUXCNC-10", 9, "G42.1 D0.25 G30"),
            ("LINUXCNC-11", 12, "G53 G0 Z0"),
            ("LINUXCNC-11", 9, "G41 D4 G53 G0 Z0"),
            ("LINUXCNC-12", 12, "G59.3"),
            ("LINUXCNC-12", 9, "G42 D4 G59.1 G1 X1. Y0"),
            ("LINUXCNC-13", 12, "G81 X1. Y1. Z-0.5 R0.1 F5."),
            ("LINUXCNC-13", 16, "G41 D4 G81 X1. Y1. Z-0.5 R0.1 F5."),
            ("LINUXCNC-14", 16, "G93\nG73 X1. Y1. Z-0.5 R0.1 Q0.1 F5."),
            ("LINUXCNC-14", 16, "G93 G73 X1. Y1. Z-0.5 R0.1 Q0.1 F5."),
            ("LINUXCNC-15", 16, "G73 R0.1 Q0.1 F5."),
            ("LINUXCNC-16", 12, "G38.3 Z-1."),
            ("LINUXCNC-16", 9, "G41 D4 G38.3 Z-1."),
            ("LINUXCNC-17", 24, "G38.2 F5."),
            ("LINUXCNC-18", 12, "G41.1 D0.25 G1 X3. Y0.5"),
            ("LINUXCNC-19", 21, "G1 X0 Y0"),
            ("LINUXCNC-20", 19, "X1. Y1."),
            ("LINUXCNC-21", 29, "M5"),
            ("LINUXCNC-22", 25, "G92"),
            ("LINUXCNC-23", 5, "G43 H-1"),
            ("LINUXCNC-24", 6, "S-1500 M3"),
            ("LINUXCNC-25", 4, "T-1 M6"),
            ("LINUXCNC-26", 4, "M6"),
        ],
    );
}

#[test]
fn exempt_codes_and_percent_wrapping_pass() {
    let set = set(LINUXCNC);
    // G28 and G92 take axis words for another purpose, so they may follow G80.
    let text = "%\nG80\nG28 Z0\nG92 X0\nG0 X1.\n%\n";
    assert_eq!(lint(text, &set), []);
    // Without M2/M30, two % lines are needed.
    let half = lint("%\nG0 X1.\n", &set);
    assert!(half.iter().any(|f| f.rule == "LINUXCNC-21"), "{half:?}");
}

/// A G93 or G41/G42 counts in the cycle's own block as well as in an earlier
/// one (the control sets feed mode and compensation before it runs motion);
/// a G40 or G94 in the cycle's block cancels the earlier state first.
#[test]
fn cycle_state_set_in_the_same_or_an_earlier_block() {
    let cycle = "G81 X1. Y1. Z-0.5 R0.1 F5.";
    for (rules, comp, inv) in [
        (TORMACH, "TORMACH-PP-13", "TORMACH-PP-14"),
        (LINUXCNC, "LINUXCNC-13", "LINUXCNC-14"),
    ] {
        let set = set(rules);
        let fired = |first: &str, second: &str, id: &str| {
            let text = format!("{first}\n{second}\nG80\nM30\n");
            lint(&text, &set)
                .iter()
                .any(|f| f.rule == id && f.line == 2)
        };
        let move0 = "G0 X0 Y0 Z1.";
        // same block
        assert!(fired(move0, &format!("G41 D4 {cycle}"), comp));
        assert!(fired(move0, &format!("G42.1 D0.25 {cycle}"), comp));
        assert!(fired(move0, &format!("G93 {cycle}"), inv));
        // earlier block
        assert!(fired("G41 D4 G1 X0 Y0 F10.", cycle, comp));
        assert!(fired("G93 G1 X0 Y0 F1.", cycle, inv));
        // cancelled in the cycle's block
        assert!(!fired(
            "G41 D4 G1 X0 Y0 F10.",
            &format!("G40 {cycle}"),
            comp
        ));
        assert!(!fired("G93 G1 X0 Y0 F1.", &format!("G94 {cycle}"), inv));
        // no state at all
        assert!(!fired(move0, cycle, comp));
        assert!(!fired(move0, cycle, inv));
    }
}

/// Turning compensation on is not "compensation on twice" in its own block.
#[test]
fn comp_on_is_not_comp_on_twice() {
    for rules in [TORMACH, LINUXCNC] {
        let set = set(rules);
        let text = "G0 X0 Y0 Z1.\nG41 D4 G1 X1. Y0 F10.\nG40 G1 X2.\nM30\n";
        assert_eq!(lint(text, &set), [], "{}", set.control);
    }
}

#[test]
fn inverse_time_needs_f_only_while_g93() {
    let set = set(TORMACH);
    let ok = "G94 G1 X1. F10.\nX2.\n";
    assert_eq!(lint(ok, &set), []);
    let bad = lint("G93 G1 X1. F10.\nX2.\n", &set);
    assert!(
        bad.iter().any(|f| f.rule == "TORMACH-PP-12" && f.line == 2),
        "{bad:?}"
    );
}
