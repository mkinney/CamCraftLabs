//! The gate and weld-line hints (CamCraftLabs#571) on parts with a hole and a boss: the weld
//! line behind the hole and round the boss core, the suggested gate in the thickest section and
//! off the show faces, two gates, a load face, the last place to fill, and the command line.

mod common;

use common::data;
use findings::{Finding, Severity};
use machinability::brep::Brep;
use mold::{Check, Settings, check};
use std::process::Command;

fn part(name: &str) -> Brep {
    machinability::reader::load(&data(&format!("parts/{name}.brep.json"))).expect("part")
}

fn run(name: &str, s: &Settings) -> Check {
    check(name, &part(name), s).expect("check")
}

fn of<'a>(c: &'a Check, rule: &str) -> Vec<(&'a Finding, &'a mold::check::Mark)> {
    c.hints
        .iter()
        .zip(&c.hint_marks)
        .filter(|(f, _)| f.rule_id == rule)
        .collect()
}

fn show(c: &Check) -> String {
    c.hints
        .iter()
        .map(|f| format!("{:?} {} | {:?}", f.severity, f.what, f.location.detail))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The face ids of the hole wall of a part (the concave cylinder).
fn hole_faces(b: &Brep) -> Vec<usize> {
    b.faces
        .iter()
        .filter(|f| f.concave == Some(true))
        .map(|f| f.id)
        .collect()
}

#[test]
fn a_weld_line_forms_behind_the_hole_away_from_the_gate() {
    let c = run("hole", &Settings::default());
    let all = show(&c);
    let gate = of(&c, "MOLD-GATE");
    assert_eq!(gate.len(), 1, "{all}");
    let g = gate[0].1.at;
    // The plate is one wall: the gate goes to the middle, left of the hole at x = 15.
    assert!(g[0] < 10.0, "{all}");
    let welds = of(&c, "MOLD-WELD");
    assert!(!welds.is_empty(), "{all}");
    let hole = hole_faces(&part("hole"));
    let (f, m) = welds
        .iter()
        .find(|(f, _)| f.what.contains("behind the D8.00 hole"))
        .unwrap_or_else(|| panic!("no weld line behind the hole:\n{all}"));
    // Behind the hole as seen from the gate: past its far side, on the line through it.
    assert!(m.at[0] > 17.0, "{:?}\n{all}", m.at);
    assert!(m.at[1].abs() < 4.0, "{:?}\n{all}", m.at);
    assert!(m.faces.iter().any(|x| hole.contains(x)), "{all}");
    assert_eq!(f.severity, Severity::Costly, "{all}");
    assert!(f.what.contains("mm of flow from the gate"), "{}", f.what);
    assert!(
        f.why
            .measured
            .as_deref()
            .unwrap_or("")
            .contains("meeting angle")
    );
    // Its source is the rule's books, with their pages.
    let src = f.why.source.document.clone().unwrap_or_default();
    assert!(src.contains("Menges") && src.contains("p. 160"), "{src}");
    assert!(src.contains("Malloy") && src.contains("Rees"), "{src}");
    // The whole weld line is behind the hole, not in front of it.
    assert!(
        welds.iter().all(|(_, m)| m.at[0] > 15.0),
        "a weld line in front of the hole:\n{all}"
    );
    assert_eq!(of(&c, "MOLD-VENT").len(), 1, "{all}");
    // Hints are advice beside the findings: the findings are those of the plain plate.
    assert!(c.report.findings.iter().all(|f| f.rule_id != "MOLD-WELD"));
}

#[test]
fn the_boss_core_hole_gets_a_weld_line_and_the_gate_goes_to_the_thick_boss() {
    let c = run("boss", &Settings::default());
    let all = show(&c);
    let gate = of(&c, "MOLD-GATE");
    // The boss (wall 4.5 mm on the 2 mm plate) is the thickest section: the gate is on it or
    // under it, inside its D12 footprint, and not in the 2 mm plate around it.
    let at = gate[0].1.at;
    assert!(at[0].hypot(at[1]) < 6.0, "{all}");
    assert!(
        gate[0]
            .0
            .why
            .measured
            .as_deref()
            .unwrap_or("")
            .contains("section"),
        "{all}"
    );
    let welds = of(&c, "MOLD-WELD");
    assert!(
        welds
            .iter()
            .any(|(f, _)| f.what.contains("in the boss round its D3.00 core hole")),
        "{all}"
    );
}

#[test]
fn a_plain_plate_has_no_weld_line() {
    let c = run("clean", &Settings::default());
    let all = show(&c);
    assert!(of(&c, "MOLD-WELD").is_empty(), "{all}");
    assert_eq!(of(&c, "MOLD-GATE").len(), 1, "{all}");
    assert_eq!(of(&c, "MOLD-VENT").len(), 1, "{all}");
}

#[test]
fn two_gates_meet_between_them() {
    let s = Settings {
        gates: vec![[-25.0, 0.0, 2.0], [25.0, 0.0, 2.0]],
        ..Settings::default()
    };
    let c = run("hole", &s);
    let all = show(&c);
    // Each gate as set is reported, in a section as thick as the thickest.
    assert_eq!(of(&c, "MOLD-GATE").len(), 3, "{all}");
    // The fronts meet head on at x = 0, 15 mm in front of the hole: that line is named for the
    // two gates, not "behind the hole" (CamCraftLabs#592 review).
    let w = of(&c, "MOLD-WELD");
    assert!(
        w.iter()
            .any(|(f, _)| f.what.contains("where the fronts of two gates meet")),
        "{all}"
    );
    assert!(
        !w.iter()
            .any(|(f, _)| f.what.contains("behind the") && f.what.contains("meet at 0 deg")),
        "{all}"
    );
    // Its faces leave out the hole wall, 15 mm away: a click on it does not select the hole.
    let hole = hole_faces(&part("hole"));
    for (f, m) in w
        .iter()
        .filter(|(f, _)| f.what.contains("where the fronts of two gates meet"))
    {
        assert!(!m.faces.is_empty(), "{}", f.what);
        assert!(
            !m.faces.iter().any(|x| hole.contains(x)),
            "{:?} {}",
            m.faces,
            f.what
        );
    }
}

#[test]
fn a_load_face_on_the_hole_does_not_grade_the_two_gate_line() {
    let s = Settings {
        gates: vec![[-25.0, 0.0, 2.0], [25.0, 0.0, 2.0]],
        load_faces: hole_faces(&part("hole")),
        ..Settings::default()
    };
    let c = run("hole", &s);
    let all = show(&c);
    let w = of(&c, "MOLD-WELD");
    let two: Vec<_> = w
        .iter()
        .filter(|(f, _)| f.what.contains("where the fronts of two gates meet"))
        .collect();
    assert!(!two.is_empty(), "{all}");
    for (f, _) in two {
        assert_ne!(f.severity, Severity::WillFail, "{all}");
        assert!(!f.what.contains("load face"), "{all}");
    }
}

#[test]
fn a_weld_line_on_a_load_face_will_fail_and_on_a_show_face_is_costly() {
    let hole = hole_faces(&part("hole"));
    let s = Settings {
        load_faces: hole.clone(),
        ..Settings::default()
    };
    let c = run("hole", &s);
    let all = show(&c);
    let w = of(&c, "MOLD-WELD");
    assert!(
        w.iter()
            .any(|(f, _)| f.severity == Severity::WillFail && f.what.contains("load face")),
        "{all}"
    );
    // The most serious hint comes first.
    assert_eq!(c.hints[0].severity, Severity::WillFail, "{all}");
}

#[test]
fn no_gate_is_suggested_on_a_show_face() {
    let free = run("boss", &Settings::default());
    let gf = of(&free, "MOLD-GATE")[0].1.faces[0];
    let s = Settings {
        cosmetic_faces: vec![gf],
        ..Settings::default()
    };
    let c = run("boss", &s);
    let all = show(&c);
    let g = of(&c, "MOLD-GATE");
    assert!(!g[0].1.faces.contains(&gf), "{all}");
    assert!(
        c.hints
            .iter()
            .any(|f| f.why.text.contains("Show and textured faces are left out"))
    );
}

#[test]
fn a_gate_off_the_part_or_an_unknown_face_is_refused() {
    let s = Settings {
        gates: vec![[500.0, 0.0, 0.0]],
        ..Settings::default()
    };
    let e = check("hole", &part("hole"), &s).expect_err("gate off the part");
    assert!(e.contains("from the part"), "{e}");
    let s = Settings {
        load_faces: vec![999],
        ..Settings::default()
    };
    let e = check("hole", &part("hole"), &s).expect_err("unknown face");
    assert!(e.contains("F999"), "{e}");
}

/// CamCraftLabs#1415: a texture on a face that the part does not have was silently no texture.
#[test]
fn a_texture_face_that_the_part_does_not_have_is_named() {
    let brep = part("hole");
    let texture = |faces: Vec<usize>| Settings {
        texture_depth: Some(0.05),
        texture_faces: faces,
        ..Settings::default()
    };
    let e = check("hole", &brep, &texture(vec![0, 999])).expect_err("unknown texture face");
    assert_eq!(e, "texture face F999 is not a face of the part");
    let last = brep.faces.len() - 1;
    assert!(check("hole", &brep, &texture(vec![0, last])).is_ok());
}

#[test]
fn casting_has_no_hints() {
    let s = mold::mcp::settings_from(&serde_json::json!({
        "path": "", "process": "gravity-permanent", "material": "aluminium-a356"
    }))
    .expect("settings");
    assert!(run("hole", &s).hints.is_empty());
}

fn mold(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_mold"))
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
fn the_command_line_prints_the_hints_with_their_source_rules() {
    let p = data("parts/hole.brep.json");
    let (code, out, err) = mold(&["check", &p]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("hint(s), advice only"), "{out}");
    assert!(
        out.contains("[MOLD-WELD] Weld-line hint: weld line"),
        "{out}"
    );
    assert!(
        out.contains("[MOLD-GATE] Gate hint: suggested gate"),
        "{out}"
    );
    assert!(out.contains("source: Menges"), "{out}");
    let (code, out, err) = mold(&["check", &p, "--format", "markdown"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("## Hints (advice only"), "{out}");
    let (code, out, err) = mold(&[
        "check",
        &p,
        "--format",
        "json",
        "--gate",
        "-25,0,2",
        "--gate",
        "25,0,2",
        "--cosmetic",
        "F1",
    ]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("json");
    assert!(v["hints"].as_array().is_some_and(|h| h.len() >= 3), "{out}");
    let (code, _, err) = mold(&["check", &p, "--gate", "1,2"]);
    assert_eq!(code, 2);
    assert!(err.contains("X,Y,Z"), "{err}");
}

#[test]
fn the_mcp_tool_takes_gates_and_faces() {
    let s = mold::mcp::settings_from(&serde_json::json!({
        "path": "", "gates": [[1.0, 2.0, 2.0]], "cosmetic_faces": [1], "load_faces": [2, 3]
    }))
    .expect("settings");
    assert_eq!(s.gates, vec![[1.0, 2.0, 2.0]]);
    assert_eq!((s.cosmetic_faces, s.load_faces), (vec![1], vec![2, 3]));
    assert!(mold::mcp::settings_from(&serde_json::json!({"path": "", "gates": [[1.0]]})).is_err());
}
