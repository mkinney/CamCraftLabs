//! Tests of the generated rule set of the Okuma OSP-P300 for machining centres
//! (CamCraftLabs#1611, docs/decisions/1611-okuma-osp-p300m.md). The programs are our own,
//! written from the cited claims of `data/ncfacts/okuma-osp-p300m.jsonl`.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::{Check, Severity};
use nc_lint::{RuleSet, lint};

const MILL: &str = "okuma-osp-p300m";
const LATHE: &str = "okuma-osp-p300";

fn read(rel: &str) -> String {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(rel)).unwrap()
}

fn facts() -> Vec<ncfacts::Fact> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    ncfacts::load_file(&root.join(format!("data/ncfacts/{MILL}.jsonl"))).unwrap()
}

fn spec() -> Spec {
    Spec::from_toml(&read(&format!("rules/generated/spec/{MILL}.toml"))).unwrap()
}

fn set(control: &str) -> RuleSet {
    RuleSet::from_toml(&read(&format!("rules/generated/{control}.toml"))).unwrap()
}

fn found(control: &str, program: &str) -> Vec<(usize, String)> {
    lint(program, &set(control))
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect()
}

/// The program gives exactly one finding: rule `OKUMA-OSP-P300M-<number>` on this line.
fn one(program: &str, line: usize, number: &str) {
    let want = vec![(line, format!("OKUMA-OSP-P300M-{number}"))];
    assert_eq!(found(MILL, program), want, "{program}");
}

fn clean(program: &str) {
    assert_eq!(found(MILL, program), vec![], "{program}");
}

#[test]
fn the_committed_file_is_what_the_generator_writes_without_drift() {
    assert_eq!(
        generate(&spec(), &facts()).unwrap(),
        read(&format!("rules/generated/{MILL}.toml"))
    );
    assert_eq!(drift(&set(MILL), &facts()), Vec::<String>::new());
}

#[test]
fn rule_counts_match_the_decision_file() {
    let rules = set(MILL).rules;
    let errors = rules.iter().filter(|r| r.severity == Severity::Error);
    assert_eq!((rules.len(), errors.count()), (24, 6));
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    let (set, sp) = (set(MILL), spec());
    for (rule, sr) in set.rules.iter().zip(&sp.rules) {
        assert_eq!(rule.id, sr.id);
        assert!(!rule.from_facts.is_empty(), "{} names no fact", rule.id);
        let fired = |text: &str| lint(text, &set).iter().any(|f| f.rule == rule.id);
        assert!(!fired(&sr.clean), "{} fires on its clean program", rule.id);
        assert!(fired(&sr.fault), "{} does not fire on its fault", rule.id);
    }
}

/// Every G or M code that a `claims` rule checks is named by one of its claims (M30 is in
/// the claim's note only, so the program end is left out here).
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for sr in spec().rules.iter().filter(|r| r.predicate == "claims") {
        let check: Check = toml::Value::Table(sr.check.clone().unwrap())
            .try_into()
            .unwrap();
        let codes: Vec<String> = match &check {
            Check::WordsTogether { triggers, .. } => triggers.clone(),
            Check::ForbiddenWhile { codes, .. } | Check::OnlyGCode { codes } => codes.clone(),
            Check::SameGroup { groups } => groups.concat(),
            _ => continue,
        };
        for code in &codes {
            let named = |cl: &nc_lint::generate::SpecClaim| {
                &cl.subject == code || cl.object.contains(code.as_str())
            };
            assert!(
                sr.claims.iter().any(named),
                "{}: no claim names {code}",
                sr.id
            );
        }
    }
}

/// A whole program: work offset, tool length offset, return level, drilling, tapping, end.
const GOOD: &str = "O1000
N10 G17 G90 G40
N20 T1
N30 M06
N40 G15 H1
N50 S1200 M03
N60 G00 X0 Y0
N70 G56 H101 Z50
N80 M08
N90 G71 Z50
N100 G81 X10 Y10 Z-12 R2 F150 M53
N110 X30
N120 G80
N130 T2
N140 M06
N150 S500 M03
N160 G00 X10 Y10
N170 G56 H102 Z50
N180 G84 X10 Y10 Z-10 R5 F500 M54
N190 X30
N200 G80
N210 G53
N220 G30 P1
N230 M30
";

#[test]
fn a_right_program_gets_no_finding() {
    clean(GOOD);
}

#[test]
fn work_offsets() {
    clean("G01 G41 X10 D1 F500\nG40 X20\nG15 H2\nM30\n");
    one("G01 G41 X10 D1 F500\nG15 H2\nM30\n", 2, "08");
}

/// G15 selects for all later blocks, G16 for its own block only (p. 64). The manual does not
/// say what the two do in one block, so there is no finding.
#[test]
fn g15_with_g16_is_open() {
    clean("G15 H1 G16 H2 X0\nM30\n");
}

/// A modal code is valid until another code of its group comes (p. 61), so two of them cannot
/// both stay valid. Codes of different groups can share a block.
#[test]
fn two_codes_of_one_modal_group() {
    one("G17 G18 X10\nM30\n", 1, "01");
    one("G43 G44 X10 D2\nM30\n", 1, "01");
    // G60 is in the group of G00 to G03 (p. 289).
    one("G60 G01 X10 F500\nM30\n", 1, "01");
    one("G00 G60 X10\nM30\n", 1, "01");
    clean("G00 X0\nG60 X10\nG01 X20 F500\nM30\n");
    // The fixed cycles and their cancel code (p. 289).
    one("G80 G81 X0 Y0 Z-10 R2 F100\nG80\nM30\n", 1, "01");
    one("G81 G83 X0 Y0 Z-10 R2 Q5 F100\nG80\nM30\n", 1, "01");
    // In the next block one cycle takes over from the other (p. 131).
    clean("G81 X0 Y0 Z-10 R2 F100\nG83 X10 Y0 Z-10 R2 Q5 F100\nG80\nM30\n");
    // A motion code in the block of a cycle is right (p. 138).
    clean("G01 G73 X0 Y0 Z-10 R2 Q5 F100\nG80 G00 X50\nM30\n");
}

/// G54 to G59 are the tool length offsets of the axes here, not work offsets.
#[test]
fn tool_length_offset() {
    clean("G56 H101 Z50\nG56 H102\nG53\nM30\n");
    one("G54 G56 H101 Z50\nM30\n", 1, "05");
    // The cancel code G53 is in the same group (p. 289).
    one("G53 G56 H101 Z50\nM30\n", 1, "23");
    one("G59 H101 G53\nM30\n", 1, "23");
    clean("G53\nG56 H101 Z50\nG53 G00 X0\nM30\n");
}

/// The return level is an M code, so a second M code in its block takes it away.
#[test]
fn return_level() {
    clean("G71 Z50\nG81 X0 Y0 Z-10 R2 F100 M53\nX20 M52\nG80\nM30\n");
    one(
        "G71 Z50\nG81 X0 Y0 Z-10 R2 F100 M53 M08\nG80\nM30\n",
        2,
        "14",
    );
}

/// M53 without a G71 before it is wrong too (p. 139), but no check kind reads the order of
/// two codes. If one comes, this test asks for the rule.
#[test]
fn return_level_without_g71_is_not_found_yet() {
    clean("G81 X0 Y0 Z-10 R2 F100 M53\nG80\nM30\n");
}

#[test]
fn fixed_cycles() {
    let cycle = "G17 G81 X0 Y0 Z-10 R2 F100\n";
    clean(&format!("{cycle}G80\nM06\nM30\n"));
    one(&format!("{cycle}M06\nM30\n"), 2, "11");
    one(&format!("{cycle}G30 P1\nM30\n"), 2, "11");
    one(&format!("{cycle}G41 X10 D1\nG80\nM30\n"), 2, "11");
    one(&format!("{cycle}G42 X10 D1\nG80\nM30\n"), 2, "11");
    // G60 is right in a cycle and does not end it (p. 137).
    clean(&format!("{cycle}G60 X10\nG80\nM30\n"));
    one(&format!("{cycle}G60 X10\nM06\nM30\n"), 3, "11");
    clean(&format!("{cycle}G17 X10\nG80\nG18\nM30\n"));
    one(&format!("{cycle}G18 X10\nG80\nM30\n"), 2, "12");
    one("G83 X0 Y0 Z-40 R2 Q5 I5 J20 F100\nG80\nM30\n", 1, "13");
}

/// A motion code in the block of a fixed cycle does not end the cycle, whatever the order
/// (p. 138: G00 to G03 cancel the fixed cycle mode only when they stand alone), so rule 11
/// sees the M06 in both orders (CamCraftLabs#1646).
#[test]
fn motion_code_with_a_fixed_cycle_keeps_the_cycle() {
    one("G81 G01 X0 Y0 Z-10 R5 F500\nM06\nM30\n", 2, "11");
    one("G01 G81 X0 Y0 Z-10 R5 F500\nM06\nM30\n", 2, "11");
    // The same for the other codes of the group (p. 138 names G00 to G03).
    one("G81 G00 X0 Y0 Z-10 R5 F500\nM06\nM30\n", 2, "11");
    one("G81 G02 X0 Y0 Z-10 R5 F500\nM06\nM30\n", 2, "11");
    one("G81 G03 X0 Y0 Z-10 R5 F500\nM06\nM30\n", 2, "11");
}

/// The `cycle_wins_in_block` key of the set rests on the p. 138 claims: G00 to G03 cancel the
/// fixed cycle mode only when they stand alone, not with a fixed cycle command in the block.
#[test]
fn cycle_wins_in_block_rests_on_the_facts() {
    assert!(set(MILL).cycle_wins_in_block);
    let facts = facts();
    for code in ["G00", "G01", "G02", "G03"] {
        let claim = facts.iter().any(|f| {
            f.subject == code
                && f.predicate == "cancels"
                && f.object == "fixed cycle mode"
                && f.pdf_page == 138
                && f.trust.is_verified()
                && f.note.as_ref().is_some_and(|n| n.contains("alone"))
        });
        assert!(
            claim,
            "no verified p. 138 claim that {code} cancels only when alone"
        );
    }
}

/// G44 turns the three-dimensional offset on and G43 cancels it (pp. 120, 123, 288). G44 must
/// not come in a fixed cycle (p. 124). P. 137 has G43 in that place: no rule on G43.
#[test]
fn three_dimensional_offset_in_a_fixed_cycle() {
    let cycle = "G81 X0 Y0 Z-10 R2 F100\n";
    one(&format!("{cycle}G44 X10 D2\nG80\nM30\n"), 2, "11");
    clean(&format!("{cycle}G80\nG44 X10 D2\nG43\nM30\n"));
    clean(&format!("{cycle}G43 X10\nG80\nM30\n"));
}

/// The dwells P and Q of a tapping cycle are optional, and a feed of an earlier block stays.
#[test]
fn tapping() {
    clean("G84 X0 Y0 Z-10 R5 F500\nG80\nM30\n");
    clean("G74 X0 Y0 Z-10 R5 P1 Q1 F500\nG80\nM30\n");
    one("G84 X0 Y0 Z-10 R5 F500\nM06\nM30\n", 2, "11");
    one("G74 X0 Y0 Z-10 R5 F500\nG41 X10 D1\nG80\nM30\n", 2, "11");
}

/// The cycles that the code table has besides G73 to G89 (pp. 289 and 291), such as synchronized
/// tapping: the state "a fixed cycle is active" follows them, so rules 11 and 12 see them.
#[test]
fn fixed_cycles_of_the_code_table() {
    for code in [
        "G79", "G272", "G273", "G274", "G281", "G282", "G283", "G284",
    ] {
        let cycle = format!("G17 {code} X0 Y0 Z-10 R5 F500\n");
        clean(&format!("{cycle}X20\nG80\nM06\nM30\n"));
        clean(&format!("{cycle}G00 X20\nM06\nM30\n"));
        one(&format!("{cycle}M06\nM30\n"), 2, "11");
        one(&format!("{cycle}G30 P1\nM30\n"), 2, "11");
        one(&format!("{cycle}G41 X10 D1\nG80\nM30\n"), 2, "11");
        one(&format!("{cycle}G44 X10 D2\nG80\nM30\n"), 2, "11");
        one(&format!("{cycle}G18 X10\nG80\nM30\n"), 2, "12");
    }
}

/// Each code of the `cycles` key is a fixed cycle in a verified claim of the code table.
#[test]
fn every_cycle_of_the_spec_is_a_fixed_cycle_in_the_facts() {
    let facts = facts();
    for code in spec().cycles {
        let named = |f: &ncfacts::Fact| {
            f.subject == code
                && f.predicate == "is_a"
                && f.trust.is_verified()
                && f.object.to_lowercase().contains("fixed cycle")
        };
        assert!(facts.iter().any(named), "no claim for {code}");
    }
}

/// The codes that the full export adds to the groups of rule 01: G33, G172, G173, G178 and G179
/// are in the group of G00 to G03 (pp. 288 and 290), G281 is in that of the cycles (p. 291).
#[test]
fn group_members_of_the_full_export() {
    for code in ["G33", "G172", "G173", "G178", "G179"] {
        one(&format!("G01 {code} X10 F100\nM30\n"), 1, "01");
        clean(&format!("G01 X0 F100\n{code} X10\nM30\n"));
    }
    one("G80 G281 X0 Y0 Z-10 R2 F100\nG80\nM30\n", 1, "01");
    one("G81 G281 X0 Y0 Z-10 R2 F100\nG80\nM30\n", 1, "01");
    clean("G81 X0 Y0 Z-10 R2 F100\nG281 X10 Z-10 R2 F100\nG80\nM30\n");
}

/// The group of G272 to G274 and G282 to G284 is not a verified fact, so rule 01 does not
/// have them. When the facts come, this test asks for the finding.
#[test]
fn group_of_synchronized_tapping_is_not_exported_yet() {
    clean("G80 G284 X0 Y0 Z-10 R5 F500\nG80\nM30\n");
}

#[test]
fn program_end() {
    clean("G00 X0\nM02\n");
    clean("G00 X0\nM30\n");
    one("G00 X0\nM05\n", 2, "22");
}

/// Points that the manual leaves open or states in two ways give no finding.
#[test]
fn open_points_give_no_finding() {
    // G04 without a time takes the last one (p. 61).
    clean("G04\nM30\n");
    // The G code table goes past the range of the address table (pp. 19, 288 and after).
    clean("G605\nM30\n");
    // H1 to H99 are not listed on p. 76, but p. 19 starts H at 1.
    clean("G56 H1 Z50\nM30\n");
    // The tool's own offsets HA to HC.
    clean("G56 HA Z50\nM30\n");
}

/// The lathe and the mill are sets of their own: G71 is a thread cycle on the lathe, with
/// words that it must have, and the return level on the mill.
#[test]
fn lathe_and_mill_stay_apart() {
    clean("G71 Z50\nM30\n");
    let lathe = found(LATHE, "G71 Z50\nM30\n");
    assert!(
        lathe
            .iter()
            .any(|(line, rule)| *line == 1 && rule == "OKUMA-OSP-P300-12"),
        "{lathe:?}"
    );
    assert!(found(LATHE, GOOD).iter().all(|(_, r)| !r.contains("P300M")));
}
