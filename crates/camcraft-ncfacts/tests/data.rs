//! The published data (`data/ncfacts` of CamCraftLabs) loads through the fold-in crate.
//! The directory exists in the Labs workspace only. Inside a CamCraft workspace the test returns
//! early, unless CAMCRAFT_NCFACTS_DATA names a data directory.

use std::path::PathBuf;

use camcraft_ncfacts::{FactSet, Query};

fn data_dir() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CAMCRAFT_NCFACTS_DATA") {
        return Some(PathBuf::from(p));
    }
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts");
    p.is_dir().then_some(p)
}

#[test]
fn published_data_loads_and_answers_a_query() {
    let Some(dir) = data_dir() else {
        eprintln!("no ncfacts data directory here; skipped");
        return;
    };
    let set = FactSet::load(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(set.len() > 100, "{} facts", set.len());
    assert!(set.controls().contains(&"haas-ngc-mill"));
    let q = Query::new().control("haas-ngc-mill");
    assert!(set.query(&q).count() > 0);
    assert!(
        set.query(&q)
            .all(|f| f.pdf_page > 0 && !f.source.is_empty())
    );
}
