//! Pinned counts for batch 5/7 of the full ncfacts export (docs/ncfacts-audit/batch-5.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 13] = [
    ("langmuir-firecontrol", 47),
    ("mach3", 844),
    ("mach4", 632),
    ("makino-edaf", 1496),
    ("masso-g3", 337),
    ("mazak-eia-iso", 1931),
    ("mazak-eia-iso-lathe", 1541),
    ("mazak-mazatrol", 1153),
    ("mazak-mazatrol-t", 1482),
    ("mitsubishi-m800", 2830),
    ("mitsubishi-m800-lathe", 3051),
    ("miyano-fanuc-lathe", 1745),
    ("okuma-osp-7000l", 437),
];

#[test]
fn batch_5_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 17526);
}

#[test]
fn batch_5_names_no_cam_or_probing_vendor() {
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
