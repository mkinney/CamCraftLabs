//! Pins for the TinyG rule set (CamCraftLabs#26): what each rule reads from the facts.

use nc_lint::{RuleSet, lint};

fn set() -> RuleSet {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/generated/tinyg.toml");
    let text = std::fs::read_to_string(path).unwrap();
    RuleSet::from_toml(&text).unwrap()
}

fn fires(program: &str, id: &str) -> bool {
    lint(program, &set()).iter().any(|f| f.rule == id)
}

#[test]
fn g43_1_and_g49_in_one_block_are_a_group_conflict() {
    assert!(fires("G43.1 G49 Z1\n", "TINYG-01"));
    assert!(!fires("G43.1 Z1\nG49\n", "TINYG-01"));
}

#[test]
fn tinyg_runs_m6_and_g64_so_there_is_no_code_list_rule() {
    let findings = lint("G21 G17 G90 G91.1 G94 G64\nT4 M6\nM30\n", &set());
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn probing_is_refused_in_inverse_time_mode_only() {
    assert!(fires("G93 F10\nG38.2 Z-5\n", "TINYG-07"));
    assert!(!fires("G94\nG38.2 Z-5 F10\n", "TINYG-07"));
    assert!(!fires("G93 F10\nG94\nG38.2 Z-5 F10\n", "TINYG-07"));
}

#[test]
fn inverse_time_needs_a_positive_f_on_each_move_not_on_the_g93_line() {
    // False error before the fix: G93 alone, the move has its F.
    assert!(!fires("G93\nG1 X1 F10\n", "TINYG-05"));
    // Real error before the fix: a modal move with no F in its block.
    assert!(fires("G93 F10\nG1 X1\nG1 X2\n", "TINYG-05"));
    assert!(fires("G93\nG1 X1 F-1\n", "TINYG-05"));
    assert!(!fires("G94\nG1 X1\n", "TINYG-05"));
}

#[test]
fn probing_in_the_same_block_as_g93_is_refused() {
    assert!(fires("G93 G38.2 Z-5 F10\n", "TINYG-07"));
}

#[test]
fn g80_then_g53_is_not_checked_today() {
    // Known limit (decision 26, 4a): the engine has no "no G0/G1 active" state.
    // If a later engine change adds the check, update this pin and the record together.
    assert!(!fires("G80\nG53 Z0\n", "TINYG-08"));
}

#[test]
fn g53_with_g0_in_the_block_is_allowed_after_an_arc() {
    assert!(!fires("G3 X1 Y1 I0 J1 F10\nG53 G0 Z0\n", "TINYG-08"));
    assert!(fires("G3 X1 Y1 I0 J1 F10\nG53 Z0\n", "TINYG-08"));
}

#[test]
fn every_rule_names_a_wiki_page() {
    for rule in &set().rules {
        assert_eq!(rule.source.doc, "TinyG wiki", "{}", rule.id);
        assert!(rule.source.page > 0, "{}", rule.id);
    }
}
