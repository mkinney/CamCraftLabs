//! A claim counts as verified at any trust level (CamCraftLabs#2 v1): a fact
//! raised to `machine-confirmed` — the contribution flow of
//! docs/ncfacts-contributing.md — must not break the rule drift check.

use nc_lint::RuleSet;
use nc_lint::generate::drift;
use ncfacts::{Fact, Trust};

const RULES: &str = r#"control = "demo"
title = "Demo"

[[rule]]
id = "DEMO-01"
kind = "max_per_block"
letter = "G"
max = 1
fact = "Demo fact."
source = { doc = "Demo manual", page = 1 }
from_facts = [{ subject = "G1", predicate = "is_a", object = "linear move", page = 1 }]
"#;

fn fact(trust: Trust) -> Fact {
    Fact {
        control: "demo".into(),
        subject: "G1".into(),
        qualifier: String::new(),
        predicate: "is_a".into(),
        object: "linear move".into(),
        note: None,
        source: "Demo manual".into(),
        edition: None,
        url: None,
        pdf_page: 1,
        printed_page: None,
        source_sha256: None,
        extractor: "person".into(),
        trust,
        extracted_at: "2026-12-06".into(),
    }
}

#[test]
fn every_trust_level_counts_as_verified() {
    let set = RuleSet::from_toml(RULES).unwrap();
    for trust in [
        Trust::PageChecked,
        Trust::IndependentExtractionAgrees,
        Trust::MachineConfirmed,
    ] {
        assert!(drift(&set, &[fact(trust)]).is_empty(), "{trust:?}");
    }
}

#[test]
fn a_changed_claim_is_still_drift() {
    let set = RuleSet::from_toml(RULES).unwrap();
    let mut f = fact(Trust::PageChecked);
    f.object = "linear motion".into();
    assert_eq!(drift(&set, &[f]).len(), 1);
}
