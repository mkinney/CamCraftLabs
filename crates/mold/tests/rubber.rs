//! Molded rubber (CamCraftLabs#619) on the test parts of data/mold/test-parts
//! (tools/mold-parts/make_parts_rubber.py): a lip seal whose lip runs out to 0 mm and the same lip
//! with a 0.25 mm flat, a grommet with a hole D2 x 8 (4 x its diameter) and the same with D4 x 8
//! (2 x); the undercut as a cost with no limit, the hardness note, and the refusals.

mod common;

use common::data;
use findings::{Finding, Severity};
use mold::Settings;

fn settings(pull: &str) -> Settings {
    Settings {
        process: "rubber".into(),
        material: "rubber".into(),
        pull: mold::settings::parse_pull(pull).expect("pull"),
        ..Settings::default()
    }
}

fn check_with(path: &str, s: &Settings) -> mold::Check {
    mold::check_file(&data(path), s).expect("check")
}

fn check(name: &str, pull: &str) -> mold::Check {
    check_with(&format!("test-parts/{name}.brep.json"), &settings(pull))
}

fn of<'a>(c: &'a mold::Check, rule: &str) -> Vec<&'a Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

fn listing(c: &mold::Check) -> String {
    c.report
        .findings
        .iter()
        .map(|f| format!("{} {:?}: {}", f.rule_id, f.severity, f.what))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_lip_that_runs_out_to_0_mm_is_a_knife_edge() {
    let c = check("rubber_seal_knife", "+y");
    let k = of(&c, "RUBBER-KNIFE-EDGE");
    assert_eq!(k.len(), 1, "{}", listing(&c));
    assert_eq!(k[0].severity, Severity::WillFail);
    assert!(k[0].what.contains("runs out to 0 mm"), "{}", k[0].what);
    assert_eq!(k[0].why.measured.as_deref(), Some("flat 0.00 mm"));
    assert_eq!(k[0].why.limit.as_deref(), Some("flat at least 0.25 mm"));
    let doc = k[0].why.source.document.clone().unwrap_or_default();
    assert!(
        doc.contains("Minnesota Rubber and Plastics") && doc.ends_with("p. 2-5"),
        "{doc}"
    );
    assert!(k[0].validate().is_ok());
}

#[test]
fn the_same_lip_with_a_0_25_mm_flat_passes() {
    let c = check("rubber_seal_flat", "+y");
    assert!(of(&c, "RUBBER-KNIFE-EDGE").is_empty(), "{}", listing(&c));
}

#[test]
fn a_flat_under_the_limit_is_still_a_knife_edge() {
    let c = check("rubber_seal_sliver", "+y");
    let k = of(&c, "RUBBER-KNIFE-EDGE");
    assert_eq!(k.len(), 1, "{}", listing(&c));
    assert!(k[0].what.contains("flat 0.10 mm wide"), "{}", k[0].what);
    assert_eq!(k[0].why.measured.as_deref(), Some("flat 0.10 mm"));
}

#[test]
fn the_seal_has_no_undercut_and_no_rule_of_injection() {
    for name in ["rubber_seal_knife", "rubber_seal_flat"] {
        let c = check(name, "+y");
        assert!(of(&c, "RUBBER-UNDERCUT").is_empty(), "{}", listing(&c));
        // Only rules of the rubber process: no rib, boss, wall, draft or gate rule.
        assert!(
            c.report
                .findings
                .iter()
                .all(|f| f.rule_id.starts_with("RUBBER-")),
            "{}",
            listing(&c)
        );
    }
}

#[test]
fn the_square_corners_of_the_seal_seen_along_the_pull_are_costly() {
    let c = check("rubber_seal_flat", "+y");
    let k = of(&c, "RUBBER-CORNER");
    assert!(!k.is_empty(), "{}", listing(&c));
    assert!(k.iter().all(|f| f.severity == Severity::Costly));
    assert_eq!(
        k[0].why.measured.as_deref(),
        Some("corner radius 0 mm"),
        "{}",
        listing(&c)
    );
    // The knife edge runs across the +Y pull: it is not read as a corner as well.
    let knife = check("rubber_seal_knife", "+y");
    assert_eq!(of(&knife, "RUBBER-CORNER").len(), k.len());
}

#[test]
fn a_hole_d2_x_8_is_four_times_its_diameter_deep() {
    let c = check("rubber_grommet_deep", "+z");
    let h = of(&c, "RUBBER-HOLE");
    assert_eq!(h.len(), 1, "{}", listing(&c));
    assert_eq!(h[0].severity, Severity::Costly);
    assert!(h[0].what.contains("hole D2.00 x 8.0"), "{}", h[0].what);
    assert!(h[0].what.contains("4.0 x its diameter"), "{}", h[0].what);
    assert_eq!(h[0].why.limit.as_deref(), Some("at most 2 x diameter"));
    // The round of the grommet and its flat faces give no other finding.
    assert_eq!(c.report.findings.len(), 1, "{}", listing(&c));
}

#[test]
fn a_hole_d4_x_8_is_twice_its_diameter_deep_and_passes() {
    let c = check("rubber_grommet_ok", "+z");
    assert!(c.report.findings.is_empty(), "{}", listing(&c));
}

#[test]
fn a_hole_under_1_27_mm_is_too_narrow() {
    let c = check("rubber_grommet_tiny", "+z");
    let h = of(&c, "RUBBER-HOLE");
    assert_eq!(h.len(), 1, "{}", listing(&c));
    assert!(h[0].what.contains("D1.00"), "{}", h[0].what);
    assert_eq!(h[0].why.limit.as_deref(), Some("at least 1.27 mm"));
}

fn undercut_check(hardness: Option<f64>) -> mold::Check {
    let s = Settings {
        hardness,
        ..settings("+z")
    };
    check_with("parts/undercut.brep.json", &s)
}

#[test]
fn an_undercut_is_costly_with_its_measure_and_no_limit() {
    let c = undercut_check(None);
    let u = of(&c, "RUBBER-UNDERCUT");
    assert!(!u.is_empty(), "{}", listing(&c));
    for f in &u {
        assert_eq!(f.severity, Severity::Costly);
        let m = f.why.measured.clone().unwrap_or_default();
        assert!(m.contains('%'), "{m}");
        assert_eq!(
            f.why.limit.as_deref(),
            Some("no limit cited (OPEN-RUBBER-UNDERCUT)")
        );
        assert!(f.why.text.contains("cites no limit"), "{}", f.why.text);
    }
    // Not the "will fail" of a rigid plastic, and no strip rule.
    assert!(of(&c, "MOLD-UNDERCUT").is_empty() && of(&c, "MOLD-STRIP").is_empty());
    assert!(
        c.report
            .findings
            .iter()
            .all(|f| f.severity != Severity::WillFail)
    );
    // No hardness given: no hardness note.
    assert!(of(&c, "RUBBER-HARDNESS").is_empty());
}

#[test]
fn a_hardness_outside_30_to_80_with_an_undercut_gets_a_note() {
    for (h, note) in [
        (20.0, true),
        (30.0, false),
        (50.0, false),
        (80.0, false),
        (90.0, true),
    ] {
        let c = undercut_check(Some(h));
        let n = of(&c, "RUBBER-HARDNESS");
        assert_eq!(n.len(), usize::from(note), "{h}: {}", listing(&c));
        if note {
            assert_eq!(n[0].severity, Severity::Note);
            assert!(n[0].what.contains(&format!("{h} Shore A")), "{}", n[0].what);
        }
    }
}

#[test]
fn a_hardness_with_no_undercut_gets_no_note() {
    let s = Settings {
        hardness: Some(20.0),
        ..settings("+z")
    };
    let c = check_with("test-parts/rubber_grommet_ok.brep.json", &s);
    assert!(c.report.findings.is_empty(), "{}", listing(&c));
}

#[test]
fn rubber_leaves_out_the_rules_that_the_guide_does_not_support() {
    // A part of ribs and bosses: no MOLD-RIB, MOLD-BOSS or gate hint for rubber.
    for name in [
        "test-parts/ribs_close",
        "test-parts/boss_wall_solid",
        "parts/clean",
    ] {
        let c = check_with(&format!("{name}.brep.json"), &settings("+z"));
        assert!(
            c.report
                .findings
                .iter()
                .all(|f| f.rule_id.starts_with("RUBBER-")),
            "{name}:\n{}",
            listing(&c)
        );
        assert!(c.hints.is_empty() && c.nominal_wall.is_none());
    }
}

#[test]
fn the_settings_are_validated_early() {
    for bad in [0.0, -5.0, 101.0, f64::NAN] {
        let s = Settings {
            hardness: Some(bad),
            ..settings("+z")
        };
        let e = mold::check_file(&data("test-parts/rubber_grommet_ok.brep.json"), &s)
            .expect_err("hardness");
        assert!(e.contains("Shore A"), "{e}");
    }
    let s = Settings {
        side_actions: vec![[0.0, 1.0, 0.0]],
        ..settings("+z")
    };
    let e = mold::check_file(&data("test-parts/rubber_grommet_ok.brep.json"), &s)
        .expect_err("side action");
    assert!(e.contains("side action"), "{e}");
    let e = mold::settings::process_and_material(Some("rubber"), Some("pp")).expect_err("pp");
    assert!(e.contains("takes rubber"), "{e}");
    assert_eq!(
        mold::settings::process_and_material(Some("rubber"), None).expect("default"),
        ("rubber".to_string(), "rubber".to_string())
    );
    let s = mold::mcp::settings_from(&serde_json::json!({"process": "rubber", "hardness": 70}))
        .expect("mcp");
    assert_eq!((s.process.as_str(), s.hardness), ("rubber", Some(70.0)));
    assert!(
        mold::mcp::settings_from(&serde_json::json!({"process": "rubber", "hardness": 0})).is_err()
    );
}

fn cli(args: &[&str]) -> (i32, String, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_mold"))
        .args(args)
        .output()
        .expect("run mold");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn the_command_line_checks_rubber_and_refuses_a_mold_and_a_bad_hardness() {
    let undercut = data("parts/undercut.brep.json");
    let (code, out, err) = cli(&[
        "check",
        &undercut,
        "--process",
        "rubber",
        "--hardness",
        "20",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("RUBBER-UNDERCUT") && out.contains("RUBBER-HARDNESS"),
        "{out}"
    );
    assert!(!out.contains("MOLD-"), "{out}");
    let (code, _, err) = cli(&["check", &undercut, "--process", "rubber", "--hardness", "x"]);
    assert_eq!((code, err.contains("Shore A")), (2, true), "{err}");
    let (code, _, err) = cli(&[
        "check",
        &undercut,
        "--process",
        "rubber",
        "--hardness",
        "150",
    ]);
    assert_eq!((code, err.contains("Shore A")), (2, true), "{err}");
    let clean = data("parts/clean.brep.json");
    let (code, _, err) = cli(&[
        "make",
        &clean,
        "--process",
        "rubber",
        "--part-body",
        "clean",
        "--out",
        "x.json",
    ]);
    assert_eq!(
        (code, err.contains("does not make a rubber mold")),
        (2, true),
        "{err}"
    );
    assert!(!std::path::Path::new("x.json").exists());
}

#[test]
fn a_hardness_for_another_process_is_refused_on_the_command_line_and_over_mcp() {
    let clean = data("parts/clean.brep.json");
    let refused = "applies to the rubber process only";
    let casting = ["--process", "gravity-sand", "--material", "aluminium-a356"];
    for command in ["check", "render"] {
        for process in [&[][..], &["--process", "injection"], &casting] {
            let args = [&[command, &clean, "--hardness", "50"][..], process].concat();
            let (code, out, err) = cli(&args);
            assert_eq!((code, err.contains(refused)), (2, true), "{args:?}: {err}");
            assert!(out.is_empty(), "{args:?}: {out}");
            // The same command without the hardness runs.
            let args = [&[command, clean.as_str()][..], process].concat();
            let (code, _, err) = cli(&args);
            assert_eq!(code, 0, "{args:?}: {err}");
        }
    }
    let call = |arguments: serde_json::Value| {
        let line = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "check_part", "arguments": arguments }
        });
        let reply = mold::mcp::handle(&line.to_string()).expect("reply");
        let v: serde_json::Value = serde_json::from_str(&reply).expect("json");
        (
            v["result"]["isError"] == true,
            v["result"]["content"][0]["text"].to_string(),
        )
    };
    let (is_error, text) = call(serde_json::json!({ "path": clean, "hardness": 50 }));
    assert!(is_error && text.contains(refused), "{text}");
    for ok in [
        serde_json::json!({ "path": clean, "hardness": null }),
        serde_json::json!({ "path": clean, "process": "rubber", "hardness": 50 }),
    ] {
        let (is_error, text) = call(ok);
        assert!(!is_error, "{text}");
    }
}

#[test]
fn mold_make_refuses_rubber_with_the_reason() {
    assert_eq!(
        mold::rubber::refuse_make("rubber"),
        Err(mold::rubber::make_refused().to_string())
    );
    assert!(mold::rubber::refuse_make("injection").is_ok());
    let b = machinability::reader::load(&data("parts/clean.brep.json")).expect("part");
    // The process of the mold, or only that of the check, each refuses.
    for (process, check_process) in [("rubber", "injection"), ("injection", "rubber")] {
        let m = mold::make::MakeSettings {
            cavities: 1,
            check: Settings {
                process: check_process.into(),
                ..settings("+z")
            },
            process: process.into(),
            mold_material: None,
            machine: "morgan-g100t".into(),
            crucible: None,
            crucible_cm3: None,
            add_draft: false,
            shrink_pct: None,
            part_body: "clean".into(),
            gate_at: None,
            cosmetic_faces: Vec::new(),
            gate: Default::default(),
            open_mold: false,
        };
        let e = mold::make::make("clean", &b, &m).expect_err("refused");
        assert_eq!(e, mold::rubber::make_refused());
    }
}
