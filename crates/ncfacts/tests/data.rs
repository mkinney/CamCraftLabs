//! Checks the committed data/ncfacts files with the loader (the intake check of CamCraftLabs#2).
//!
//! This file pins the six pilot controls. The full export adds one `data_batch_<n>.rs` per batch
//! with the counts of its own controls, so batches can land in any order.

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

#[test]
fn committed_data_loads_and_validates() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    // Per-control counts from the "exported" column of docs/ncfacts-audit.md. A truncated
    // or partly re-exported file fails here; a deliberate change updates both places.
    let want = [
        ("fanuc-0if-mc", 1482),
        ("grbl", 240),
        ("haas-ngc-mill", 2603),
        ("linuxcnc", 1356),
        ("sinumerik-840d", 12574),
        ("tormach-pathpilot", 1679),
    ];
    let controls = set.controls();
    for (c, n) in want {
        assert!(controls.contains(&c), "{c}: pilot control missing");
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
}

#[test]
fn every_control_file_has_a_pinned_count() {
    // A control file that no test pins (this file or a data_batch_<n>.rs) would load and pass.
    // The batch files are scanned as text, so batches can still land in any order.
    let tests = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut pinned = String::new();
    for e in std::fs::read_dir(&tests).unwrap_or_else(|e| panic!("{e}")) {
        let p = e.unwrap_or_else(|e| panic!("{e}")).path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == "data.rs" || (name.starts_with("data_batch_") && name.ends_with(".rs")) {
            pinned.push_str(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{e}")));
        }
    }
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for c in set.controls() {
        assert!(
            pinned.contains(&format!("(\"{c}\", ")),
            "{c}: no pinned count in any test"
        );
    }
}

#[test]
fn message_manual_with_no_open_license_exports_nothing() {
    // docs/ncfacts-audit/batch-1.md e: every fact of the AGIE message manual is a message-list
    // entry. The AGIE facts in data/ come from the input-format manual (CamCraftLabs#539).
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut facts = set.by_control("agie-agievision");
    assert!(facts.all(|f| f.source.contains("Description of input formats")));
}

#[test]
fn held_out_sources_are_absent() {
    // docs/ncfacts-audit.md b (measuring-cycle subjects) and f (no public title).
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let dropped = [
        "calibrate probe (shopmill)",
        "measure tool (shopmill)",
        "workpiece zero measurement (shopmill)",
        "ShopMill tool measurement",
        "B-axis tool measurement (shopturn)",
        "two tool holders tool measurement (shopturn)",
    ];
    for s in dropped {
        assert_eq!(set.by_subject("sinumerik-840d", s).count(), 0, "{s}");
    }
    assert!(!set.iter().any(|f| f.source.starts_with("DMG")));
}

#[test]
fn every_fact_cites_a_source_page() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    assert!(set.iter().all(|f| f.pdf_page >= 1 && !f.source.is_empty()));
}

#[test]
fn query_by_subject_finds_a_known_fact() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    assert!(set.by_subject("linuxcnc", "G43").count() > 0);
    assert!(set.by_subject("grbl", "g10 l2").count() > 0);
}

#[test]
fn no_v0_verified_field_remains_in_committed_data() {
    // The v1 migration (CamCraftLabs#91) rewrote every v0 `"verified":"yes"` to
    // `"trust":"page-checked"`. The loader still reads v0 lines, but the committed
    // data must hold none, so one format is the format of the repo.
    let mut left = Vec::new();
    for e in std::fs::read_dir(data_dir()).unwrap_or_else(|e| panic!("{e}")) {
        let p = e.unwrap_or_else(|e| panic!("{e}")).path();
        let is_jsonl = p.extension().is_some_and(|x| x == "jsonl");
        if is_jsonl
            && std::fs::read_to_string(&p)
                .unwrap_or_else(|e| panic!("{e}"))
                .contains("\"verified\"")
        {
            left.push(p);
        }
    }
    assert!(left.is_empty(), "v0 `verified` field in: {left:?}");
}
