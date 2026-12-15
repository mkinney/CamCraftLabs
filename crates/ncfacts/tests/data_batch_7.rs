//! Pinned counts for batch 7/7 of the full ncfacts export (docs/ncfacts-audit/batch-7.md).

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

const WANT: [(&str, usize); 13] = [
    ("ruida-rdc644xg", 112),
    ("sinumerik-801t", 450),
    ("sinumerik-808d-mill", 1954),
    ("sinumerik-808d-turn", 1804),
    ("sinumerik-810m", 451),
    ("sinumerik-828d-mill", 6399),
    ("sinumerik-840c", 349),
    ("sinumerik-one", 4335),
    ("sodick-edm", 386),
    ("tinyg", 224),
    ("uccnc", 377),
    ("weihong-ncstudio-plasma", 107),
    ("winpcnc", 193),
];

#[test]
fn batch_7_counts_match_the_audit() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    for (c, n) in WANT {
        assert_eq!(set.by_control(c).count(), n, "{c}: fact count");
    }
    let total: usize = WANT.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 17141);
}

#[test]
fn batch_7_names_no_cam_or_probing_vendor() {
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
