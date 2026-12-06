//! Checks the committed data/kg-facts files with the loader (the intake check of CamCraftLabs#2).

use std::path::PathBuf;

use kg_facts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/kg-facts")
}

#[test]
fn committed_data_loads_and_validates() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    // Per-control counts from the "exported" column of docs/kg-facts-audit.md. A truncated
    // or partly re-exported file fails here; a deliberate change updates both places.
    let want = [
        ("fanuc-0if-mc", 468),
        ("grbl", 235),
        ("haas-ngc-mill", 2601),
        ("linuxcnc", 1326),
        ("sinumerik-840d", 8855),
        ("tormach-pathpilot", 1170),
    ];
    let names: Vec<&str> = want.iter().map(|(c, _)| *c).collect();
    assert_eq!(set.controls(), names);
    for (c, n) in want {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    assert_eq!(set.len(), 14655);
}

#[test]
fn held_out_sources_are_absent() {
    // docs/kg-facts-audit.md b (measuring-cycle subjects) and f (no public title).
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
