//! Pinned counts for batch 4/7 of the full ncfacts export (docs/ncfacts-audit/batch-4.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 13] = [
    ("haas-classic-mill", 1692),
    ("haas-ngc-lathe", 1860),
    ("haas-rotary", 346),
    ("heidenhain-itnc530", 4171),
    ("heidenhain-tnc426", 497),
    ("heidenhain-tnc620", 1210),
    ("heidenhain-tnc640", 5230),
    ("heidenhain-tnc7", 2073),
    ("hurco-winmax", 1295),
    ("hypertherm-edge-connect", 531),
    ("hypertherm-phoenix", 542),
    ("knd-10m", 346),
    ("knd-k0t", 298),
];

#[test]
fn batch_4_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 20091);
}

#[test]
fn batch_4_names_no_cam_or_probing_vendor() {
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
