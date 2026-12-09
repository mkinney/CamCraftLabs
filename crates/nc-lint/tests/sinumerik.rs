//! Seeded-fault tests for the Sinumerik 840D sl / 828D mill rule set (facts in
//! data/ncfacts/sinumerik-840d.jsonl): one clean program, and for each rule one
//! fault seeded into it. Also checks that the approach keywords (`NORM`) do not
//! hide a block from the rules, and that other multi-letter words still do.

use nc_lint::{RuleSet, lint};

const SINUMERIK: &str = include_str!("../../../rules/generated/sinumerik-840d.toml");

/// A clean program in the style of CamCraft's Sinumerik post. Line numbers
/// below refer to it (1-based).
const BASE: &str = "\
; seeded-fault base
N10 G17 G710 G90 G94 G54 G40 G80
N20 T1 D1 M6
N30 S9500 M3
N40 G0 X5 Y-9 Z10
N50 G4 F1
N60 G110 X0 Y0
N70 G1 G41 NORM X5 Y0 Z2.5 F800
N80 G1 X0 Y10 F800
N90 G1 G40 X5 Y-9 F800
N100 G73 X20 Y10 Z-24 R0 Q18 F60
N110 G80
N120 G83 X20 Y10 Z-24 R0 Q8 F60
N130 G80
N140 M2
";

fn set() -> RuleSet {
    match RuleSet::from_toml(SINUMERIK) {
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
fn sinumerik_each_rule_fires_on_its_fault() {
    let set = set();
    let clean = lint(BASE, &set);
    assert!(clean.is_empty(), "base not clean: {clean:?}");
    let faults: &[(&str, usize, &str)] = &[
        ("SINUMERIK-01", 6, "N50 G4 F1 G90"),
        ("SINUMERIK-02", 6, "N50 G4"),
        ("SINUMERIK-03", 7, "N60 G110 X0 Y0 G90"),
        ("SINUMERIK-03", 7, "N60 G112 X0 G91"),
        ("SINUMERIK-04", 11, "N100 G73 X20 Y10 Z-24 R0 F60"),
        ("SINUMERIK-04", 13, "N120 G83 X20 Y10 Z-24 R0 F60"),
        // The finding is on the G41 block (line 8), not on the line that lost its D.
        ("SINUMERIK-05", 3, "N20 T1 M6"),
        ("SINUMERIK-06", 8, "N70 G1 G41 NORM F800"),
        ("SINUMERIK-07", 9, "N80 G18 G1 X0 Y10 F800"),
        ("SINUMERIK-08", 11, "N100 G1 G73 X20 Y10 Z-24 R0 Q18 F60"),
        ("SINUMERIK-08", 13, "N120 G83 G2 X20 Y10 Z-24 R0 Q8 F60"),
    ];
    for (id, line, with) in faults {
        let found = lint(&seed(*line, with), &set);
        let at = if *id == "SINUMERIK-05" { 8 } else { *line };
        assert!(
            found.iter().any(|f| f.rule == *id && f.line == at),
            "{id} did not fire at line {line} on `{with}`: {found:?}"
        );
    }
    // SINUMERIK-09 is a whole-program rule: it reports the last block.
    let no_end = BASE.replace("N140 M2\n", "N140 M5\n");
    assert!(
        lint(&no_end, &set).iter().any(|f| f.rule == "SINUMERIK-09"),
        "SINUMERIK-09 did not fire on a program with no M2"
    );
    for r in &set.rules {
        assert!(
            r.id == "SINUMERIK-09" || faults.iter().any(|f| f.0 == r.id),
            "{} has no seeded fault",
            r.id
        );
    }
}

#[test]
fn approach_keywords_do_not_hide_a_block_but_other_words_do() {
    let set = set();
    // `NORM` is a listed keyword: the G41 block is still checked.
    let seeded = seed(8, "N70 G1 G41 NORM F800");
    assert!(lint(&seeded, &set).iter().any(|f| f.rule == "SINUMERIK-06"));
    // `KONTX` is not: the block is a macro statement that no rule reads.
    let hidden = seed(8, "N70 G1 G41 KONTX F800");
    assert!(lint(&hidden, &set).iter().all(|f| f.rule != "SINUMERIK-06"));
}

#[test]
fn sinumerik_rules_are_errors_except_the_d_word_check() {
    for r in &set().rules {
        // A tool change can activate an edge with no D word (MD20270), so
        // SINUMERIK-05 is only a warning.
        let want = if r.id == "SINUMERIK-05" {
            nc_lint::Severity::Warning
        } else {
            nc_lint::Severity::Error
        };
        assert_eq!(r.severity, want, "{}", r.id);
    }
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
