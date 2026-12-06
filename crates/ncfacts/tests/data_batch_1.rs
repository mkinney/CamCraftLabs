//! Pinned counts for batch 1/7 of the full ncfacts export (docs/ncfacts-audit/batch-1.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 14] = [
    ("adtech-hc", 434),
    ("agie-agievision", 7),
    ("bridgeport-dx32", 105),
    ("brother-speedio", 2202),
    ("brother-tc-s2d", 403),
    ("brother-tc225", 208),
    ("buildbotics", 257),
    ("carbide-motion", 36),
    ("carvera", 169),
    ("centroid-cnc12", 1120),
    ("charmilles-sinker", 105),
    ("charmilles-wedm", 1476),
    ("cincinnati-a2100di", 2016),
    ("cincinnati-cl-laser", 493),
];

#[test]
fn batch_1_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 9031);
}

#[test]
fn batch_1_names_no_cam_or_probing_vendor() {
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
