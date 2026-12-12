//! Coverage of the 57 kg controls of CamCraftLabs#435 (batches 8-11 of the ncfacts export).
//!
//! The counts are pinned in data_batch_<n>.rs. This file checks that every control of the
//! issue list is either in data/ncfacts or is one of the three that export nothing on purpose.

use std::path::PathBuf;

use ncfacts::FactSet;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts")
}

/// The list in the body of CamCraftLabs#435.
const ISSUE_LIST: [&str; 57] = [
    "agie-agievision",
    "allen-bradley-9series",
    "anilam-3000m",
    "anilam-4200t",
    "anilam-5000m",
    "anilam-6000m",
    "beckhoff-twincat-cnc",
    "bosch-cc100m",
    "brother-tc31a",
    "brother-tc32b",
    "cincinnati-acramatic-2100e",
    "deckel-dialog-2101",
    "doosan-ezguide-i-lathe",
    "doosan-puma-lathe",
    "doosan-puma-mx-tt",
    "doosan-puma-tt-31i",
    "dynapath-delta",
    "emco-winnc-sinumerik-operate-mc",
    "emco-winnc-sinumerik810-tc",
    "fadal-cnc88",
    "fanuc-0i-ma",
    "fanuc-15i-mb",
    "fanuc-16i-18i-mb",
    "fanuc-16i-18i-tb",
    "fanuc-20-ta",
    "fanuc-21i-mb",
    "fluidnc",
    "heidenhain-millplus",
    "heidenhain-tnc128",
    "heidenhain-tnc135",
    "heidenhain-tnc415",
    "huazhong-hnc21m",
    "knd-k100ti",
    "kse-pca",
    "lnc-mill",
    "matcam-waterjet",
    "mazak-preview-laser",
    "mazak-smoothg-lathe",
    "mazak-smoothx",
    "milltronics-centurion7",
    "mitsubishi-m700v-lathe",
    "mitsubishi-m700v-mc",
    "num-1060m",
    "num-1060t",
    "num-760t",
    "okuma-osp-u100m",
    "okuma-osp5020l",
    "osai-10",
    "renishaw-okuma",
    "romi-fanuc-0itd-lathe",
    "sinumerik-801",
    "sinumerik-802d-mill",
    "sinumerik-802d-turn",
    "syntec-lathe",
    "syntec-mill",
    "traub-tx8f",
    "yasnac-lx3",
];

/// Controls whose every fact was dropped or held, with the audit that records why.
const EXPORTS_NOTHING: [(&str, &str); 3] = [
    // Message manual only; held as a bulk list.
    ("agie-agievision", "docs/ncfacts-audit/batch-1.md"),
    // Probe-vendor software manual only; dropped whole (clean room).
    ("renishaw-okuma", "docs/ncfacts-audit/batch-6.md"),
    // Probing-cycle manual only; dropped whole (clean room).
    ("num-760t", "docs/ncfacts-audit/batch-11.md"),
];

#[test]
fn every_issue_435_control_is_exported_or_recorded_as_empty() {
    let set = FactSet::load_dir(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let empty: Vec<&str> = EXPORTS_NOTHING.iter().map(|(c, _)| *c).collect();
    for c in ISSUE_LIST {
        let n = set.by_control(c).count();
        if empty.contains(&c) {
            assert_eq!(n, 0, "{c}: recorded as exporting nothing, but has facts");
        } else {
            assert!(n > 0, "{c}: in the CamCraftLabs#435 list but not exported");
        }
    }
}

#[test]
fn empty_controls_have_no_file_and_name_their_audit() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (c, audit) in EXPORTS_NOTHING {
        assert!(
            !data_dir().join(format!("{c}.jsonl")).exists(),
            "{c}: file present"
        );
        let text = std::fs::read_to_string(root.join(audit)).unwrap_or_else(|e| panic!("{e}"));
        assert!(text.contains(c), "{c}: not named in {audit}");
    }
}

#[test]
fn issue_list_has_no_duplicates() {
    let mut v = ISSUE_LIST.to_vec();
    v.sort_unstable();
    v.dedup();
    assert_eq!(v.len(), ISSUE_LIST.len());
}
