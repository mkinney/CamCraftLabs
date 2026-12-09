//! Seeded-fault tests for the Sinumerik 810M mill rule set (facts in
//! data/ncfacts/sinumerik-810m.jsonl): one clean program, and for each rule
//! one fault seeded into it. Also checks that an R-parameter definition line
//! is a macro statement that no rule reads.

use nc_lint::{RuleSet, lint};

const SINUMERIK_810M: &str = include_str!("../../../rules/generated/sinumerik-810m.toml");

/// A clean program in the style of CamCraft's Sinumerik 810M post. Line
/// numbers below refer to it (1-based).
const BASE: &str = "\
%MPF1
(VMC 3-AXIS)
(SETUP: Setup1)
G17 G71 G90 G94 G54 G40 G80
G0 G53 Z0 D0
T1 M6
D1
S4500 M3
M8
G0 Z5
G0 X-5 Y5
G1 X-5 Y5 Z-2 F100
G1 X45 Y5 Z-2 F500
G2 X45 Y13 Z-2 I0 J8 F500
R05=0 R10=6 F60
L83 P1
G0 X45 Y13 Z5
M9
M5
G0 G53 Z0 D0
M30
";

fn set() -> RuleSet {
    match RuleSet::from_toml(SINUMERIK_810M) {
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
        + "\n"
}

#[test]
fn sinumerik_810m_each_rule_fires_on_its_fault() {
    let set = set();
    let clean = lint(BASE, &set);
    assert!(clean.is_empty(), "base not clean: {clean:?}");
    let faults: &[(&str, usize, &str)] = &[
        ("SINUMERIK-810M-01", 9, "M8 G04 X1 G1"),
        ("SINUMERIK-810M-02", 9, "M8 G04"),
        ("SINUMERIK-810M-03", 11, "G0 G1 X-5 Y5"),
        ("SINUMERIK-810M-04", 4, "G17 G18 G71 G90 G94 G54 G40 G80"),
        ("SINUMERIK-810M-05", 4, "G17 G71 G90 G94 G54 G40 G41 G80"),
        ("SINUMERIK-810M-06", 4, "G17 G71 G90 G94 G54 G55 G40 G80"),
        ("SINUMERIK-810M-07", 4, "G17 G71 G70 G90 G94 G54 G40 G80"),
        ("SINUMERIK-810M-08", 4, "G17 G71 G90 G94 G54 G40 G80 G81"),
        ("SINUMERIK-810M-09", 4, "G17 G71 G90 G91 G94 G54 G40 G80"),
        ("SINUMERIK-810M-10", 4, "G17 G71 G90 G94 G95 G54 G40 G80"),
        ("SINUMERIK-810M-11", 21, "M30 M17"),
        ("SINUMERIK-810M-12", 8, "S4500 M3 M5"),
        ("SINUMERIK-810M-13", 21, "M5"),
    ];
    for (id, line, with) in faults {
        let found = lint(&seed(*line, with), &set);
        assert!(
            found.iter().any(|f| f.rule == *id),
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
fn r_parameter_definitions_are_macro_statements() {
    let set = set();
    // The R-parameter line before the cycle call is a macro statement: no
    // rule reads it, even a dwell written on it.
    let seeded = seed(15, "R05=0 R10=6 F60 G04");
    assert!(lint(&seeded, &set).is_empty());
    // The same dwell in its own block is read.
    let seeded = seed(15, "G04");
    let found = lint(&seeded, &set);
    assert!(
        found.iter().any(|f| f.rule == "SINUMERIK-810M-02"),
        "the dwell on the macro line did not fire: {found:?}"
    );
}

#[test]
fn control_id_is_the_ncfacts_file_name() {
    let id = set().control;
    let facts = format!(
        "{}/../../data/ncfacts/{id}.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    assert!(
        std::path::Path::new(&facts).exists(),
        "no ncfacts file {facts}"
    );
}
