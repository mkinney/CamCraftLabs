//! Seeded-fault tests for the Heidenhain TNC ISO (DIN/ISO) mill rule set
//! (facts in data/ncfacts/heidenhain-tnc640.jsonl): one clean program, and for
//! each rule one fault seeded into it. Also checks that the `%` header and end
//! block frame the program and that a multi-letter word still makes its block
//! a macro statement.

use nc_lint::{RuleSet, lint};

const HEIDENHAIN: &str = include_str!("../../../rules/generated/heidenhain-tnc640.toml");

/// A clean program in the style of CamCraft's Heidenhain post. Line numbers
/// below refer to it (1-based).
const BASE: &str = "\
%VMC_3-AXIS G71 *
N10 ; SETUP: Setup1*
N20 ; OPERATION: Face1 - FACING*
N30 T1 G17 S4500*
N40 M3*
N50 G00 G40 G90 Z+5*
N60 G00 X-5 Y+5*
N70 G01 X-5 Y+5 Z-2 F100*
N80 G01 X+45 Y+5 Z-2 F500*
N90 G02 X+45 Y+13 Z-2 I+0 J+8 F500*
N100 G200 Q200=+2 Q201=-8 Q206=+60 Q202=+4 Q203=+0 Q204=+2 Q210=+0 Q211=+0 Q395=+0*
N110 G00 X-5 Y+5 Z+0 M99*
N120 G247 Q339=1*
N130 G207 Q200=+2 Q201=-12 Q239=+1.5 Q203=+0 Q204=+2*
N140 M9*
N150 M5*
N160 M2*
N99999999 %VMC_3-AXIS G71 *
";

fn set() -> RuleSet {
    match RuleSet::from_toml(HEIDENHAIN) {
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
fn heidenhain_each_rule_fires_on_its_fault() {
    let set = set();
    let clean = lint(BASE, &set);
    assert!(clean.is_empty(), "base not clean: {clean:?}");
    let faults: &[(&str, usize, &str)] = &[
        ("HEIDENHAIN-ISO-01", 17, "N160 M5*"),
        ("HEIDENHAIN-ISO-02", 1, "; no header here*"),
        ("HEIDENHAIN-ISO-02", 18, "N99999998 %VMC_3-AXIS G71 *"),
        ("HEIDENHAIN-ISO-03", 11, "N100 G200*"),
        (
            "HEIDENHAIN-ISO-04",
            11,
            "N100 G200 Q200=+2 Q201=-999999 Q206=+60 Q202=+4 Q203=+0 Q204=+2 Q210=+0 Q211=+0 Q395=+0*",
        ),
        (
            "HEIDENHAIN-ISO-05",
            11,
            "N100 G200 Q200=+2 Q201=-8 Q206=+100000 Q202=+4 Q203=+0 Q204=+2 Q210=+0 Q211=+0 Q395=+0*",
        ),
        (
            "HEIDENHAIN-ISO-06",
            14,
            "N130 G207 Q200=+2 Q201=-12 Q239=+100 Q203=+0 Q204=+2*",
        ),
        ("HEIDENHAIN-ISO-07", 12, "N110 G00 M99*"),
        ("HEIDENHAIN-ISO-08", 13, "N120 G247*"),
        ("HEIDENHAIN-ISO-09", 11, "N100 G200 Q200=+2 X*"),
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
fn header_and_end_block_frame_the_program() {
    let set = set();
    // The `%` header and the `N99999999 %` end block are program markers:
    // no rule reads them, and the frame rule wants both.
    let seeded = seed(1, "G01 X+5*");
    let found = lint(&seeded, &set);
    assert!(
        found.iter().any(|f| f.rule == "HEIDENHAIN-ISO-02"),
        "a program without a % header did not fire: {found:?}"
    );
}

#[test]
fn a_percent_in_a_comment_does_not_swallow_the_block() {
    let set = set();
    // Review probe: a `%` in a comment (an operation or setup name can carry
    // one) is text, not a program marker. The block is still read, so the
    // cycle rule still fires on G200 without Q.
    let seeded = seed(11, "N100 G200 ; 100% feed*");
    let found = lint(&seeded, &set);
    assert!(
        found.iter().any(|f| f.rule == "HEIDENHAIN-ISO-03"),
        "a % in a comment hid the block: {found:?}"
    );
}

#[test]
fn a_percent_in_a_comment_is_not_a_header() {
    let set = set();
    // Review probe: with no `%` header, a first line whose comment carries a
    // `%` must not count as the header: the frame rule still fires.
    let seeded = seed(1, "N5 ; STEPOVER 40%*");
    let found = lint(&seeded, &set);
    assert!(
        found.iter().any(|f| f.rule == "HEIDENHAIN-ISO-02"),
        "a % in a comment counted as the header: {found:?}"
    );
}

#[test]
fn multi_letter_words_still_make_a_macro() {
    let set = set();
    // A Klartext word left in an ISO program: the block is a macro statement
    // that no rule reads, and the frame is still there.
    let seeded = seed(7, "N60 CYCL DEF 200 DRILLING*");
    let found = lint(&seeded, &set);
    assert!(
        found.is_empty(),
        "a macro block produced findings: {found:?}"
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
