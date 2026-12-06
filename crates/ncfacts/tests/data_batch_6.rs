//! Pinned counts for batch 6/7 of the full ncfacts export (docs/ncfacts-audit/batch-6.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 12] = [
    ("okuma-osp-e100l", 2296),
    ("okuma-osp-e100m", 2689),
    ("okuma-osp-p200l", 1926),
    ("okuma-osp-p200m", 2538),
    ("okuma-osp-p300", 157),
    ("okuma-osp-u100l", 1114),
    ("okuma-osp5000l-g", 1279),
    ("okuma-osp5020m", 2427),
    ("planetcnc", 235),
    ("prototrak", 378),
    ("richauto", 161),
    ("ruida-rdc6445g", 120),
];

#[test]
fn batch_6_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 15320);
}

#[test]
fn batch_6_names_no_cam_or_probing_vendor() {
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
