//! Tests of the lane: the family table and the fault file in `lane/`, and a
//! run over a small fixture checkout.

use std::path::{Path, PathBuf};

use super::*;
use crate::lane_report::render;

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

/// A fixture checkout in a fresh temporary directory.
struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("nclint-lane-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("examples/catalog")).unwrap();
        std::fs::create_dir_all(root.join(G)).unwrap();
        for (path, text) in files {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        Fixture(root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const CLEAN: &str = "%\nO0001\nG21\nG90 G17 G40 G49 G80\nT1 M6\nG43 H1\nS1000 M3\n\
                     G00 X0. Y0. Z5.\nG01 Z-1. F100.\nG01 X10.\nM30\n%\n";

#[test]
fn lane_lints_each_program_with_its_family_rules() {
    let haas_bad = CLEAN.replace("O0001\n", "").replace("M30", "M9 M30");
    let fx = Fixture::new(
        "run",
        &[
            (&format!("{G}/drill_peck.nc"), CLEAN),
            (&format!("{G}/haas/drill_peck.nc"), &haas_bad),
            (&format!("{G}/mazak/drill_peck.nc"), "G01 X10 Y10\n"),
            (&format!("{G}/new-post/drill_peck.nc"), CLEAN),
            (&format!("{G}/drill_peck.cl"), "not a program"),
        ],
    );
    let f = fam();
    let sets = load_rule_sets(&rules_dir(), &f).unwrap();
    let files = run(&fx.0, &f, &sets).unwrap();
    let paths: Vec<&str> = files.iter().map(|x| x.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            format!("{G}/drill_peck.nc"),
            format!("{G}/haas/drill_peck.nc"),
            format!("{G}/mazak/drill_peck.nc"),
            format!("{G}/new-post/drill_peck.nc"),
        ]
    );
    assert!(files[0].findings.is_empty());
    assert_eq!(files[1].findings.len(), 1);
    assert_eq!(files[1].findings[0].rule, "HAAS-NGC-MILL-02");
    assert!(files[2].rules.is_none() && files[2].mapped && files[2].findings.is_empty());
    assert!(!files[3].mapped);

    let lane = Lane {
        files,
        seeds: Vec::new(),
    };
    assert!(lane.failed());
    let report = render(&lane, "fixture");
    assert!(report.contains("- Result: **FAIL**"), "{report}");
    assert!(
        report.contains("line 10: error[HAAS-NGC-MILL-02]"),
        "{report}"
    );
    assert!(
        report.contains("| Mazak post: no rule set yet | 1 |"),
        "{report}"
    );
    assert!(
        report.contains(&format!("Not mapped: 1\n- {G}/new-post/drill_peck.nc")),
        "{report}"
    );
}

#[test]
fn seeded_faults_fail_the_lane_and_a_stale_anchor_is_not_caught() {
    let fx = Fixture::new("seed", &[(&format!("{G}/drill_peck.nc"), CLEAN)]);
    let f = fam();
    let sets = load_rule_sets(&rules_dir(), &f).unwrap();
    let fault = |find: &str, replace: &str| Fault {
        rule: "FANUC-0IF-MC-01".into(),
        file: format!("{G}/drill_peck.nc"),
        find: find.into(),
        replace: replace.into(),
        what: "test".into(),
    };
    let faults = [
        fault("\nG01 X10.\n", "\nG01 X10\n"),
        fault("\nG01 X99.\n", "\nG01 X99\n"),
        fault("\nG01 X10.\n", "\nG01 X10. Y5.\n"),
    ];
    let seeds = seed(&fx.0, &f, &sets, &faults);
    assert!(seeds[0].caught, "{}", seeds[0].detail);
    assert!(
        !seeds[1].caught && seeds[1].detail.contains("not found"),
        "{}",
        seeds[1].detail
    );
    assert!(
        !seeds[2].caught && seeds[2].detail.contains("did not fire"),
        "{}",
        seeds[2].detail
    );

    let clean = Lane {
        files: run(&fx.0, &f, &sets).unwrap(),
        seeds: seeds[..1].to_vec(),
    };
    assert!(!clean.failed());
    let missed = Lane {
        seeds: seeds.clone(),
        ..clean.clone()
    };
    assert!(missed.failed());
    assert!(render(&missed, "x").contains("| **no** |"));
}

#[test]
fn missing_root_is_an_error() {
    let f = fam();
    let err = f
        .programs_in(Path::new("/nonexistent-camcraft"))
        .unwrap_err();
    assert!(err.contains("root not found"), "{err}");
}

#[test]
fn rule_set_with_the_wrong_control_is_an_error() {
    let fx = Fixture::new(
        "ctl",
        &[(
            "rules/fanuc-0if-mc.toml",
            "control = \"other\"\ntitle = \"x\"\nrule = []\n",
        )],
    );
    let f = Families {
        roots: vec![],
        programs: vec![],
        families: vec![Family {
            patterns: vec!["**".into()],
            rules: Some("fanuc-0if-mc".into()),
            readback: false,
            grbl_sim: false,
            note: "x".into(),
        }],
    };
    let err = load_rule_sets(&fx.0.join("rules"), &f).unwrap_err();
    assert!(err.contains("expected `fanuc-0if-mc`"), "{err}");
}
