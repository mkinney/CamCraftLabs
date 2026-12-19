//! MACH-HARDEN on the stored test parts (CamCraftLabs#617): blind holes give a note, and the
//! setting off or a material that is not a steel gives no finding.
mod common;

use common::data;
use machinability::{Analysis, Settings, analyze_with_brep};

fn run(part: &str, material: &str, hardened: bool) -> Analysis {
    let s = Settings {
        material: material.into(),
        hardened,
        ..Settings::default()
    };
    analyze_with_brep(&data(&format!("parts/{part}.brep.json")), &s)
        .unwrap_or_else(|e| panic!("{part}: {e}"))
        .1
}

fn harden(a: &Analysis) -> Vec<String> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-HARDEN")
        .map(|f| f.what.clone())
        .collect()
}

#[test]
fn a_blind_hole_is_a_note() {
    let a = run("deep_hole", "tool-steel-o1", true);
    let f: Vec<_> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-HARDEN")
        .collect();
    assert_eq!(f.len(), 1, "{:?}", harden(&a));
    assert!(f[0].what.ends_with("1 blind hole"), "{}", f[0].what);
    assert_eq!(f[0].severity, findings::Severity::Note);
    let fixes: Vec<&str> = f[0].suggestions.iter().map(|s| s.fix.as_str()).collect();
    assert!(fixes[0].contains("through hole"), "{fixes:?}");
}

#[test]
fn a_through_hole_gives_no_finding() {
    // odd_hole: one slanted hole through the block, no inside edge
    assert_eq!(
        harden(&run("odd_hole", "tool-steel-o1", true)),
        Vec::<String>::new()
    );
}

#[test]
fn a_thin_wall_beside_a_thick_floor_is_reported() {
    let w = harden(&run("thin_wall", "tool-steel-o1", true));
    assert!(
        w.iter()
            .any(|x| x.contains("a 1.0 mm section joins a 8.0 mm section")),
        "{w:?}"
    );
}

#[test]
fn the_setting_off_or_aluminium_gives_no_finding() {
    for (material, on) in [("tool-steel-o1", false), ("aluminum-6061", true)] {
        assert_eq!(
            harden(&run("deep_hole", material, on)),
            Vec::<String>::new()
        );
        assert_eq!(
            harden(&run("thin_wall", material, on)),
            Vec::<String>::new()
        );
    }
}

#[test]
fn the_cli_flag_turns_the_check_on() {
    let run = |extra: &[&str]| {
        let part = data("parts/deep_hole.brep.json");
        let mut args = vec!["analyze", part.as_str(), "--material", "tool-steel-o1"];
        args.extend_from_slice(extra);
        args.extend_from_slice(&["--format", "json"]);
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .args(&args)
            .output()
            .unwrap_or_else(|e| panic!("run machinability: {e}"));
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).contains("\"MACH-HARDEN\"")
    };
    assert!(run(&["--hardened"]));
    assert!(!run(&[]));
}

#[test]
fn the_mcp_input_takes_true_or_false_only() {
    use machinability::mcp::settings_from;
    use serde_json::json;
    let on =
        settings_from(&json!({ "path": "p", "hardened": true })).unwrap_or_else(|e| panic!("{e}"));
    assert!(on.hardened);
    let off = settings_from(&json!({ "path": "p" })).unwrap_or_else(|e| panic!("{e}"));
    assert!(!off.hardened);
    assert!(settings_from(&json!({ "path": "p", "hardened": "yes" })).is_err());
}
