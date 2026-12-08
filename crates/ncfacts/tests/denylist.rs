//! CI intake check (CamCraftLabs#2, scope 4): the clean-room source denylist.
//! AGENTS.md: no facts from Autodesk posts or their output, probing macro code
//! or other CAM software. The pilot audit dropped the Siemens Measuring Cycles
//! manual and Tormach's CAM Driven Probing page, and states that no exported
//! fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS
//! (docs/ncfacts-audit.md). The copied-text check needs the cited pages, which
//! are private, and stays a manual audit (docs/ncfacts.md).

use std::path::PathBuf;

use ncfacts::FactSet;

/// Denied source substrings, matched case-insensitively. "fusion" alone is not
/// denied: Mazak's MAZATROL FUSION is a control generation, not Autodesk Fusion.
const DENIED: [&str; 9] = [
    "autodesk",
    "fusion 360",
    "hsmworks",
    "renishaw",
    "wips",
    ".cps",
    "measuring cycles",
    "cam driven probing",
    "probing macro",
];

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

#[test]
fn no_fact_comes_from_a_denied_source() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let mut n = 0;
    for f in set.iter() {
        n += 1;
        let s = f.source.to_lowercase();
        for d in DENIED {
            assert!(
                !s.contains(d),
                "{}/{} {}: source {:?} contains the denied {d:?}",
                f.control,
                f.subject,
                f.predicate,
                f.source
            );
        }
    }
    assert!(
        n > 1000,
        "the data should hold every control's facts, found {n}"
    );
}
