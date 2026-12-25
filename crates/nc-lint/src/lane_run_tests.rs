//! The lane run over a fixture checkout: programs are linted with their
//! family rules, seeded faults are caught, and a rule set whose control does
//! not match its file is refused.

use super::*;
use crate::lane_report::render;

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

/// CamCraftLabs#1167: CamCraft's `2d/qa-q01-plate` is a Tormach program. PathPilot
/// makes the decimal point optional (Tormach Knowledge Base, Programming -
/// 1100MX, p.2), so the lane must not lint it with the Fanuc rules.
#[test]
fn the_machine_of_a_catalog_case_picks_the_rule_set() {
    const C: &str = "examples/catalog";
    let tormach = "(Tormach 770MX)\nG21 G17 G90 G91.1 G94 G40 G49 G80\nT1 M6\nG43 H1\n\
                   S5800 M3\nG0 X-5 Y5\nG1 X3 Y9 Z-1 F300\nM30\n";
    let fanuc = CLEAN.replace("G01 X10.", "G01 X10");
    let fx = Fixture::new(
        "case",
        &[
            (&format!("{C}/2d/a/a.nc"), &fanuc),
            (
                &format!("{C}/2d/a/case.toml"),
                "machine = \"3-axis mill\"\n",
            ),
            (&format!("{C}/2d/b/b.nc"), tormach),
            (
                &format!("{C}/2d/b/case.toml"),
                "machine = \"Tormach 770MX\"\n",
            ),
            (&format!("{C}/2d/c/c.nc"), &tormach.replace(" F300", "")),
            (
                &format!("{C}/2d/c/case.toml"),
                "machine = \"Tormach 770MX\"\n",
            ),
            (&format!("{C}/2d/d/d.nc"), CLEAN),
            (&format!("{C}/2d/d/case.toml"), "machine = \"New mill\"\n"),
            (&format!("{C}/2d/e/e.nc"), &fanuc),
        ],
    );
    let mut f = fam();
    f.read_cases(&fx.0).unwrap();
    let sets = load_rule_sets(&rules_dir(), &f).unwrap();
    let files = run(&fx.0, &f, &sets).unwrap();
    let got: Vec<(Option<&str>, bool, usize)> = files
        .iter()
        .map(|x| (x.rules.as_deref(), x.mapped, x.findings.len()))
        .collect();
    assert_eq!(
        got,
        [
            (Some("fanuc-0if-mc"), true, 1), // a Fanuc case still fails on `X10`
            (Some("tormach-pathpilot"), true, 0),
            (Some("tormach-pathpilot"), true, 1), // no F: a PathPilot finding
            (None, false, 0),                     // an unknown machine is named, not guessed
            (Some("fanuc-0if-mc"), true, 1),      // no case.toml: the path decides
        ],
        "{files:?}"
    );

    std::fs::write(fx.0.join(format!("{C}/2d/a/case.toml")), "machine = [").unwrap();
    let err = fam().read_cases(&fx.0).unwrap_err();
    assert!(err.contains("2d/a/case.toml"), "{err}");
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
fn rule_set_with_the_wrong_control_is_an_error() {
    let fx = Fixture::new(
        "ctl",
        &[(
            "rules/fanuc-0if-mc.toml",
            "control = \"other\"\ntitle = \"x\"\n[[rule]]\nid = \"X\"\nfact = \"x\"\n\
             source = { doc = \"D\", page = 1 }\nkind = \"word_format\"\n",
        )],
    );
    let f = Families {
        roots: vec![],
        programs: vec![],
        cases: BTreeMap::new(),
        families: vec![Family {
            patterns: vec!["**".into()],
            machines: vec![],
            rules: Some("fanuc-0if-mc".into()),
            readback: false,
            grbl_sim: false,
            note: "x".into(),
        }],
    };
    let err = load_rule_sets(&fx.0.join("rules"), &f).unwrap_err();
    assert!(err.contains("expected `fanuc-0if-mc`"), "{err}");
}
