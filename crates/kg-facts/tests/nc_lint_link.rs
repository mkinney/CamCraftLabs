//! Link test: an nc-lint rule's cited fact exists in data/kg-facts (CamCraftLabs#1 and #2).
//! nc-lint rules cite the kg document id; kg-facts carries the public title (docs/kg-facts-audit.md, d).

use std::path::PathBuf;

use kg_facts::{FactSet, Key};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Text of one `[[rule]]` table of a rules file, found by its id.
fn rule_block(text: &str, id: &str) -> Option<String> {
    text.split("[[rule]]")
        .find(|b| b.contains(&format!("id = \"{id}\"")))
        .map(str::to_owned)
}

#[test]
fn haas_one_m_code_rule_cites_an_exported_fact() {
    let rules = std::fs::read_to_string(repo().join("rules/haas-ngc-mill.toml"))
        .unwrap_or_else(|e| panic!("rules file: {e}"));
    let block = rule_block(&rules, "HAAS-NGC-MILL-02").expect("rule HAAS-NGC-MILL-02");
    assert!(block.contains("kind = \"max_per_block\""), "{block}");
    assert!(
        block.contains("source = { doc = \"96-8210-RevV-2025-12\", page = 236 }"),
        "{block}"
    );

    let set = FactSet::load_dir(&repo().join("data/kg-facts")).unwrap_or_else(|e| panic!("{e}"));
    let key = Key {
        control: "haas-ngc-mill",
        subject: "program-format",
        qualifier: "",
        predicate: "same_block",
    };
    let hit = set.by_key(key).find(|f| {
        f.object == "maximum one M-code per block"
            && f.source == "Haas Mill Operator's Manual, Next Generation Control, 96-8210"
            && f.edition.as_deref() == Some("Rev V, 2025-12")
            && f.pdf_page == 236
    });
    assert!(
        hit.is_some(),
        "the fact cited by HAAS-NGC-MILL-02 is missing"
    );
}
