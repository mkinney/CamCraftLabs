//! Pinned counts for batch 3/7 of the full ncfacts export (docs/ncfacts-audit/batch-3.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 13] = [
    ("fanuc-0id", 2289),
    ("fanuc-0if-lathe", 1350),
    ("fanuc-0md", 221),
    ("fanuc-15b-cutting", 178),
    ("fanuc-15b-mc", 1050),
    ("fanuc-30i-lathe", 1927),
    ("fanuc-30i-mc", 2124),
    ("fanuc-macro-b", 268),
    ("g2core", 196),
    ("grblhal", 523),
    ("gsk-218m", 473),
    ("gsk-980tb", 403),
    ("haas-classic-lathe", 1282),
];

#[test]
fn batch_3_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 12284);
}

#[test]
fn batch_3_names_no_cam_or_probing_vendor() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let banned = ["autodesk", "fusion 360", "hsmworks", "renishaw", "wips"];
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let note = f.note.as_deref().unwrap_or("");
            let text = format!("{} {} {} {note}", f.subject, f.qualifier, f.object).to_lowercase();
            for b in banned {
                assert!(!text.contains(b), "{c} {}: names {b}", f.subject);
            }
        }
    }
}
