//! Pinned counts for batch 2/7 of the full ncfacts export (docs/ncfacts-audit/batch-2.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 13] = [
    ("cincinnati-hawk-fanuc", 400),
    ("cnc46208-lathe", 367),
    ("emco-winnc-fanuc0-mc", 262),
    ("emco-winnc-fanuc0-tc", 384),
    ("emco-winnc-fanuc21-mb", 252),
    ("emco-winnc-fanuc21-tb", 401),
    ("fagor-8035t", 1337),
    ("fagor-8037m", 1249),
    ("fagor-8037t", 1170),
    ("fagor-8055m", 1702),
    ("fagor-8055t", 1793),
    ("fagor-8065", 2453),
    ("fagor-8070", 2106),
];

#[test]
fn batch_2_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 13876);
}

#[test]
fn batch_2_names_no_cam_or_probing_vendor() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let banned = ["autodesk", "fusion 360", "hsmworks", "renishaw", "wips"];
    for (c, _) in WANT {
        for f in set.by_control(c) {
            let text = format!(
                "{} {} {} {}",
                f.subject,
                f.qualifier,
                f.object,
                f.note.as_deref().unwrap_or("")
            )
            .to_lowercase();
            for b in banned {
                assert!(!text.contains(b), "{c} {}: names {b}", f.subject);
            }
        }
    }
}
