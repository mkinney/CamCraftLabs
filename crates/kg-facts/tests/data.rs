//! Checks the committed data/kg-facts files with the loader (the intake check of CamCraftLabs#2).

use std::path::PathBuf;

use kg_facts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/kg-facts")
}

#[test]
fn committed_data_loads_and_validates() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let want = [
        "fanuc-0if-mc",
        "grbl",
        "haas-ngc-mill",
        "linuxcnc",
        "sinumerik-840d",
        "tormach-pathpilot",
    ];
    assert_eq!(set.controls(), want);
    for c in want {
        assert!(set.by_control(c).count() > 0, "{c} has no facts");
    }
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
