//! The ncfacts-extract pipeline's output meets the loader (CamCraftLabs#6).
//!
//! The golden files were written by the ncfacts-extract adapter (tools/ncfacts-extract);
//! tests/test_adapter.py regenerates demo-1.jsonl byte-identically, so these tests check
//! the same bytes the pipeline writes. The grbl golden is a verified, audited run on the
//! public GRBL v1.1 wiki (github.com/gnea/grbl); it merges with the committed grbl data.
//!
//! With NCFRACTS_EXTRACT_E2E_FILE set (the CI end-to-end step), the file a live CLI run
//! wrote is loaded here too.

use std::path::{Path, PathBuf};

use ncfacts::{FactSet, Trust, load_file, merge};

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/ncfacts-extract/tests/golden")
        .join(name)
}

fn data_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/ncfacts")
        .join(name)
}

fn load(p: &Path) -> Vec<ncfacts::Fact> {
    load_file(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn extract_golden_files_load() {
    for name in ["demo-1.jsonl", "grbl.jsonl"] {
        let facts = load(&golden(name));
        assert!(!facts.is_empty(), "{name}: the golden file is empty");
        assert!(
            facts.iter().all(|f| f.trust == Trust::PageChecked),
            "{name}: unverified fact"
        );
    }
}

#[test]
fn extract_golden_grbl_merges_with_the_committed_data() {
    let a = FactSet::from_facts(load(&data_file("grbl.jsonl"))).expect("committed grbl data");
    let b = FactSet::from_facts(load(&golden("grbl.jsonl"))).expect("golden grbl run");
    let r = merge(&a, &b, 10).expect("merge");
    // The merge never drops a claim: merged is A plus B's claims that A does not hold identically.
    assert_eq!(r.merged.len(), a.len() + b.len() - r.matched_claims);
    // The run shares keys with the committed data: it either confirms them or disagrees.
    assert!(
        r.matched_keys + r.disagreements.len() > 0,
        "the golden run shares no key with the committed grbl data"
    );
    // At least one shared key carries different objects: a disagreement a person must decide.
    assert!(
        !r.disagreements.is_empty(),
        "expected a disagreement (same key, different object) between the run and the committed data"
    );
    for d in &r.disagreements {
        assert!(
            !d.only_a.is_empty() || !d.only_b.is_empty(),
            "disagreement with no objects: {:?}",
            d.key
        );
    }
}

#[test]
fn e2e_cli_output_loads() {
    let Ok(path) = std::env::var("NCFRACTS_EXTRACT_E2E_FILE") else {
        eprintln!("NCFRACTS_EXTRACT_E2E_FILE not set: the live end-to-end check runs in CI");
        return;
    };
    let facts = load(Path::new(&path));
    assert!(!facts.is_empty(), "the end-to-end run wrote no facts");
    assert!(facts.iter().all(|f| f.trust == Trust::PageChecked));
}
