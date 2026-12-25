//! Tests of the lane: the family table, the generated rule directory, and a
//! run over a small fixture checkout.

use std::path::{Path, PathBuf};

use super::*;

const FAMILIES: &str = include_str!("../../../lane/families.toml");
const G: &str = "crates/app/tests/golden/nc";

fn rules_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/generated")
}

fn hand_rules_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules")
}

fn fam() -> Families {
    Families::from_toml(FAMILIES).unwrap()
}

#[test]
fn family_table_names_generated_rule_sets_that_load() {
    let f = fam();
    let sets = load_rule_sets(&rules_dir(), &f).unwrap();
    assert_eq!(
        sets.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "fanuc-0if-mc",
            "grbl",
            "grblhal",
            "haas-ngc-mill",
            "heidenhain-tnc640",
            "linuxcnc",
            "mach4",
            "sinumerik-810m",
            "sinumerik-840d",
            "tinyg",
            "tormach-pathpilot"
        ]
    );
    assert!(sets.values().all(|set| !set.rules.is_empty()));
}

#[test]
fn hand_written_rule_sets_are_retired_pointers() {
    let f = fam();
    // A pointer has no rule: a run with it would pass every program, so it does not load.
    for id in f.rule_set_ids() {
        let text = std::fs::read_to_string(hand_rules_dir().join(format!("{id}.toml"))).unwrap();
        assert!(text.contains("rule = []"), "{id}");
        let e = RuleSet::from_toml(&text).unwrap_err();
        assert!(e.contains("nothing would be checked"), "{id}: {e}");
    }
}

#[test]
fn posts_map_to_their_families() {
    let f = fam();
    let rules = |p: &str| f.family_of(p).and_then(|x| x.rules.as_deref());
    let rb = |p: &str| f.family_of(p).is_some_and(|x| x.readback);
    for (path, want, readback) in [
        (format!("{G}/drill_peck.nc"), Some("fanuc-0if-mc"), true),
        (format!("{G}/synth_fanuc.nc"), Some("fanuc-0if-mc"), true),
        (format!("{G}/arc_planes.nc"), Some("fanuc-0if-mc"), false),
        (
            format!("{G}/haas/arc_planes.nc"),
            Some("haas-ngc-mill"),
            false,
        ),
        (
            format!("{G}/fanuc/probe_corner.nc"),
            Some("fanuc-0if-mc"),
            false,
        ),
        (
            format!("{G}/multiaxis_deburr_tilthead.nc"),
            Some("fanuc-0if-mc"),
            false,
        ),
        (
            format!("{G}/inch/fanuc/drill_peck.nc"),
            Some("fanuc-0if-mc"),
            true,
        ),
        (
            format!("{G}/inverted/fanuc_x.nc"),
            Some("fanuc-0if-mc"),
            true,
        ),
        (
            format!("{G}/haas/drill_peck.nc"),
            Some("haas-ngc-mill"),
            true,
        ),
        (
            format!("{G}/haas/probe_bore_centre.nc"),
            Some("haas-ngc-mill"),
            false,
        ),
        (
            format!("{G}/inch/haas/drill_peck.nc"),
            Some("haas-ngc-mill"),
            true,
        ),
        (
            format!("{G}/program_entry/haas_pause_home.nc"),
            Some("haas-ngc-mill"),
            true,
        ),
        (format!("{G}/synth_haas.nc"), Some("haas-ngc-mill"), true),
        (format!("{G}/synth_mazak.nc"), None, false),
        (
            format!("{G}/synth_tormach.nc"),
            Some("tormach-pathpilot"),
            true,
        ),
        (format!("{G}/synth_linuxcnc.nc"), Some("linuxcnc"), true),
        (
            "examples/catalog/multiaxis/wrapped/wrapped.nc".into(),
            Some("tormach-pathpilot"),
            true,
        ),
        (
            format!("{G}/tormach/drill_peck.nc"),
            Some("tormach-pathpilot"),
            false,
        ),
        (
            format!("{G}/tormach/probe_face.nc"),
            Some("tormach-pathpilot"),
            false,
        ),
        (
            format!("{G}/inch/tormach/drill_peck.nc"),
            Some("tormach-pathpilot"),
            false,
        ),
        (
            format!("{G}/linuxcnc/drill_peck.nc"),
            Some("linuxcnc"),
            false,
        ),
        (format!("{G}/tormach-lathe/x.nc"), None, false),
        (format!("{G}/mach4/drill_peck.nc"), Some("mach4"), false),
        (format!("{G}/grblhal/drill_peck.nc"), Some("grblhal"), false),
        (format!("{G}/synth_grblhal.nc"), Some("grblhal"), false),
        (format!("{G}/carvera/drill_peck.nc"), None, false),
        (format!("{G}/tinyg/drill_peck.nc"), Some("tinyg"), false),
        (format!("{G}/synth_tinyg.nc"), Some("tinyg"), false),
        (format!("{G}/synth_mach4.nc"), Some("mach4"), false),
        (
            format!("{G}/sinumerik/drill_peck.nc"),
            Some("sinumerik-840d"),
            false,
        ),
        (
            format!("{G}/inch/sinumerik/drill_peck.nc"),
            Some("sinumerik-840d"),
            false,
        ),
        (
            format!("{G}/synth_sinumerik.nc"),
            Some("sinumerik-840d"),
            false,
        ),
        (
            format!("{G}/sinumerik-810m/drill_peck.nc"),
            Some("sinumerik-810m"),
            false,
        ),
        (
            format!("{G}/synth_sinumerik-810m.nc"),
            Some("sinumerik-810m"),
            false,
        ),
        (
            format!("{G}/heidenhain/drill_peck.nc"),
            Some("heidenhain-tnc640"),
            false,
        ),
        (
            format!("{G}/synth_heidenhain.nc"),
            Some("heidenhain-tnc640"),
            false,
        ),
        (format!("{G}/mach3/drill_peck.nc"), None, false),
        (format!("{G}/doosan-dnm/drill_peck.nc"), None, false),
        (
            "examples/catalog/2d/slots/slots.nc".into(),
            Some("fanuc-0if-mc"),
            true,
        ),
        (
            "examples/catalog/probing/probe-face/probe-face.nc".into(),
            Some("fanuc-0if-mc"),
            false,
        ),
        (
            "examples/catalog/multiaxis/five-axis/five-axis.nc".into(),
            Some("fanuc-0if-mc"),
            false,
        ),
        (
            "examples/catalog/turning/bushing/bushing.nc".into(),
            None,
            false,
        ),
    ] {
        assert_eq!(rules(&path), want, "{path}");
        assert_eq!(rb(&path), readback, "{path}");
    }
    assert!(f.family_of(&format!("{G}/new-post/x.nc")).is_none());
    assert!(f.family_of("examples/catalog/5d/new/new.nc").is_none());
}

#[test]
fn missing_root_is_an_error() {
    let f = fam();
    let err = f
        .programs_in(Path::new("/nonexistent-camcraft"))
        .unwrap_err();
    assert!(err.contains("root not found"), "{err}");
}

#[cfg(test)]
#[path = "lane_run_tests.rs"]
mod run_tests;
