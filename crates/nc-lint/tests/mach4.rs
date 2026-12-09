//! Seeded-fault tests for the Mach4 mill rule set (facts from the Mach4 Mill
//! Programming Guide, in data/ncfacts/mach4.jsonl): one clean program, and for
//! each rule one fault seeded into it.

use nc_lint::{RuleSet, Severity, lint};

const MACH4: &str = include_str!("../../../rules/generated/mach4.toml");

/// A clean Mach4 mill program. Line numbers below refer to it (1-based).
const BASE: &str = "\
(seeded-fault base)
G21
G90 G94 G91.1 G40 G49 G80 G17 G64
G54
T4 M6
G43 H4
S1500 M3
M8
G0 X0 Y0 Z1.
G1 Z-0.1 F100
G2 X2. Y0 I1. J0
G2 X0 Y0 R1.
G4 P0.5
G11
G54.1 P3
M98 P1001
M62 P1
G93
G1 X5. F20.
G94
M5
M30
";

fn set() -> RuleSet {
    match RuleSet::from_toml(MACH4) {
        Ok(s) => s,
        Err(e) => panic!("{e}"),
    }
}

fn seed(line: usize, with: &str) -> String {
    BASE.lines()
        .enumerate()
        .map(|(i, l)| if i + 1 == line { with } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn mach4_each_rule_fires_on_its_fault() {
    let set = set();
    let clean = lint(BASE, &set);
    assert!(clean.is_empty(), "base not clean: {clean:?}");
    let faults: &[(&str, usize, &str)] = &[
        ("MACH4-01", 13, "G4"),
        ("MACH4-02", 13, "G4 P0.5 G90"),
        ("MACH4-03", 15, "G54.1"),
        ("MACH4-04", 15, "G65"),
        ("MACH4-04", 15, "G66"),
        ("MACH4-05", 16, "M98"),
        ("MACH4-06", 17, "M62"),
        ("MACH4-06", 17, "M65"),
        ("MACH4-07", 11, "G2 X2. Y0 R1. I1. J0"),
        ("MACH4-08", 19, "G1 X5."),
        ("MACH4-09", 7, "S1500 M3 M8"),
        ("MACH4-10", 14, "G11 G90"),
    ];
    for (id, line, with) in faults {
        let found = lint(&seed(*line, with), &set);
        assert!(
            found.iter().any(|f| f.rule == *id && f.line == *line),
            "{id} did not fire at line {line} on `{with}`: {found:?}"
        );
    }
    for r in &set.rules {
        assert!(
            faults.iter().any(|f| f.0 == r.id),
            "{} has no seeded fault",
            r.id
        );
    }
}

#[test]
fn mach4_g11_rule_is_a_warning_and_the_rest_are_errors() {
    for r in &set().rules {
        let want = if r.id == "MACH4-10" {
            Severity::Warning
        } else {
            Severity::Error
        };
        assert_eq!(r.severity, want, "{}", r.id);
    }
}
