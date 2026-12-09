//! Pins for the grblHAL rule set (CamCraftLabs#26): known limits and the pages of each fact.

use nc_lint::{RuleSet, lint};

fn set() -> RuleSet {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/generated/grblhal.toml");
    let text = std::fs::read_to_string(path).unwrap();
    RuleSet::from_toml(&text).unwrap()
}

fn guidance(set: &RuleSet, id: &str) -> String {
    let rule = set.rules.iter().find(|r| r.id == id).unwrap();
    rule.advice.why.clone().unwrap_or_else(|| rule.fact.clone())
}

#[test]
fn g10_without_p_is_flagged_and_g10_l0_is_a_known_false_positive() {
    let set = set();
    let flagged = |p: &str| lint(p, &set).iter().any(|f| f.rule == "GRBLHAL-03");
    assert!(flagged("G10 L2 X0 Y0\n"));
    assert!(!flagged("G10 L2 P1 X0 Y0\n"));
    // The engine cannot read the L value; the rule text says so.
    assert!(flagged("G10 L0\n"));
    let text = guidance(&set, "GRBLHAL-03");
    assert!(text.contains("G10 L0") && text.contains("false positive"));
}

#[test]
fn rules_that_span_pages_name_every_page() {
    let set = set();
    for page in ["page 11", "page 14", "page 8"] {
        assert!(
            guidance(&set, "GRBLHAL-10").contains(page),
            "10 lacks {page}"
        );
    }
    for page in ["page 12", "page 21"] {
        assert!(
            guidance(&set, "GRBLHAL-13").contains(page),
            "13 lacks {page}"
        );
    }
}
