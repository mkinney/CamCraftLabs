//! Tests of the lane: the family table and the fault file in `lane/`, and a
//! run over a small fixture checkout.

use std::path::{Path, PathBuf};

use super::*;

const FAMILIES: &str = include_str!("../../../lane/families.toml");
const FAULTS: &str = include_str!("../../../lane/seeded-faults.toml");
const FAULTS_CONTROLS: &str = include_str!("../../../lane/seeded-faults-controls.toml");
const FAULTS_GRBLHAL: &str = include_str!("../../../lane/seeded-faults-grblhal.toml");
const FAULTS_TINYG: &str = include_str!("../../../lane/seeded-faults-tinyg.toml");
const FAULTS_MACH4: &str = include_str!("../../../lane/seeded-faults-mach4.toml");
const FAULTS_SINUMERIK: &str = include_str!("../../../lane/seeded-faults-sinumerik.toml");
const FAULTS_HEIDENHAIN: &str = include_str!("../../../lane/seeded-faults-heidenhain.toml");
const FAULTS_SINUMERIK_810M: &str = include_str!("../../../lane/seeded-faults-sinumerik-810m.toml");
const G: &str = "crates/app/tests/golden/nc";

fn rules_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules")
}

fn fam() -> Families {
    Families::from_toml(FAMILIES).unwrap()
}

#[test]
fn family_table_names_rule_sets_that_load() {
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
fn every_error_rule_has_a_seeded_fault() {
    let f = fam();
    let sets = load_rule_sets(&rules_dir(), &f).unwrap();
    let mut faults = faults_from_toml(FAULTS).unwrap();
    faults.extend(faults_from_toml(FAULTS_CONTROLS).unwrap());
    faults.extend(faults_from_toml(FAULTS_MACH4).unwrap());
    faults.extend(faults_from_toml(FAULTS_SINUMERIK).unwrap());
    faults.extend(faults_from_toml(FAULTS_GRBLHAL).unwrap());
    faults.extend(faults_from_toml(FAULTS_TINYG).unwrap());
    faults.extend(faults_from_toml(FAULTS_HEIDENHAIN).unwrap());
    faults.extend(faults_from_toml(FAULTS_SINUMERIK_810M).unwrap());
    for set in sets.values() {
        for rule in set.rules.iter().filter(|r| r.severity == Severity::Error) {
            assert!(
                faults.iter().any(|x| x.rule == rule.id),
                "{} has no seeded fault",
                rule.id
            );
        }
    }
    for x in &faults {
        let id = f.family_of(&x.file).and_then(|y| y.rules.as_deref());
        let set = id.and_then(|i| sets.get(i));
        // The lane counts a fault as caught only when its rule fires as an
        // error, so a fault for a warning rule would fail every run.
        assert!(
            set.is_some_and(|s| s
                .rules
                .iter()
                .any(|r| r.id == x.rule && r.severity == Severity::Error)),
            "fault for {} is in {}, whose rule set has no error rule of that id",
            x.rule,
            x.file
        );
        assert_ne!(x.find, x.replace, "{}", x.rule);
    }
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
