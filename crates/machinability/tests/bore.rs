//! Boring examples and counterexamples from CamCraftLabs#638; provenance: our own
//! triangulated turned parts, with lengths and expected limits calculated by hand.

mod common;
mod data_ids;

use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::rules::{Hit, rules};
use machinability::{Settings, analyze, bore, holes};
#[path = "common/bore_part.rs"]
mod turned;
use turned::part;

fn settings() -> Settings {
    Settings {
        bored_holes: vec![2],
        ..Settings::default()
    }
}

fn hits(b: &Brep, s: &Settings) -> Vec<Hit> {
    holes::check(&rules().expect("rules"), b, &Mesh::from_brep(b), s).expect("holes check")
}

fn bored(h: &[Hit]) -> Vec<&Hit> {
    h.iter()
        .filter(|h| h.finding.rule_id == bore::RULE)
        .collect()
}

#[test]
fn issue_through_bore_over_five_d_is_costly_without_duplicate_drill_finding() {
    let b = part(25.4, 140.0, 0.0, false, true);
    let h = hits(&b, &settings());
    let f = &bored(&h)[0].finding;
    assert_eq!(f.severity, Severity::Costly);
    assert_eq!(f.why.measured.as_deref(), Some("5.51 x D"));
    assert!(f.why.text.contains("8 x D"));
    assert!(f.why.text.contains("Circular milling"));
    assert!(!h.iter().any(|h| h.finding.rule_id == "MACH-HOLE-DEEP"));
    assert_eq!(bored(&h)[0].faces, [2]);
}

#[test]
fn issue_declared_blind_bore_is_costly() {
    let h = hits(&part(30.0, 40.0, 0.0, false, false), &settings());
    let f = &bored(&h)[0].finding;
    assert_eq!(f.severity, Severity::Costly);
    assert_eq!(f.why.measured.as_deref(), Some("0.00 mm axial chip room"));
    assert_eq!(f.why.limit.as_deref(), Some("7.50 mm (D / 4) if bored"));
    assert!(f.why.text.contains("circular milling does not need"));
    assert!(bored(&h)[0].faces.len() > 1);
}

#[test]
fn issue_smaller_pilot_eight_mm_deep_leaves_room() {
    let h = hits(&part(30.0, 40.0, 8.0, false, false), &settings());
    assert!(bored(&h).is_empty());
}

/// A counterbore over a through hole: the axis runs into the open, so the bore has
/// its chip room, however small the hole at the shoulder is (CamCraftLabs#1640).
#[test]
fn counterbore_over_a_through_hole_gets_no_bore_finding() {
    let b = turned::part_cbore_through(11.2, 6.6, 7.0, 13.0);
    let h = hits(&b, &Settings::default());
    assert!(
        bored(&h).is_empty(),
        "{:?}",
        h.iter()
            .map(|h| h.finding.rule_id.clone())
            .collect::<Vec<_>>()
    );
}

/// A stepped blind bore with a short pilot keeps the finding, with the room measured
/// below the shoulder (CamCraftLabs#1640).
#[test]
fn stepped_blind_bore_with_a_short_pilot_keeps_the_finding() {
    let h = hits(&part(11.23, 20.0, 2.0, false, false), &Settings::default());
    let f = &bored(&h)[0].finding;
    assert_eq!(f.severity, Severity::Note);
    assert_eq!(f.why.measured.as_deref(), Some("2.00 mm axial chip room"));
}

#[test]
fn thresholds_and_cone_tips_are_measured_at_the_full_diameter_wall() {
    for cone in [false, true] {
        for (room, count) in [(7.49, 1), (7.5, 0), (8.0, 0)] {
            let h = hits(&part(30.0, 40.0, room, cone, false), &settings());
            assert_eq!(bored(&h).len(), count, "room {room}, cone {cone}");
        }
    }
    for (depth, count) in [(149.99, 0), (150.0, 0), (150.01, 1)] {
        let h = hits(&part(30.0, depth, 0.0, false, true), &settings());
        assert_eq!(bored(&h).len(), count, "depth {depth}");
    }
}

#[test]
fn only_large_wall_length_counts_above_a_deep_step() {
    let h = hits(&part(30.0, 140.0, 50.0, false, false), &settings());
    assert!(bored(&h).is_empty());
}

#[test]
fn common_drills_keep_the_drill_rule_while_nonstandard_and_oversize_holes_get_bore_rule() {
    for (d, bore_count, drill_count) in [(25.4, 0, 1), (25.43, 1, 0), (32.0, 0, 1), (32.5, 1, 0)] {
        let h = hits(&part(d, d * 5.5, 0.0, false, true), &Settings::default());
        assert_eq!(bored(&h).len(), bore_count, "D{d}");
        assert_eq!(
            h.iter()
                .filter(|h| h.finding.rule_id == "MACH-HOLE-DEEP")
                .count(),
            drill_count,
            "D{d}"
        );
    }
}

#[test]
fn chip_room_is_invariant_under_rotation_and_reversed_axis() {
    let b = part(30.0, 40.0, 7.0, false, false);
    let rotated = common::transform(&b, |[x, y, z]| [z + 30.0, x - 50.0, y + 10.0], false);
    assert_eq!(
        bored(&hits(&rotated, &settings()))[0]
            .finding
            .why
            .measured
            .as_deref(),
        Some("7.00 mm axial chip room")
    );
    let flipped = common::transform(&b, |[x, y, z]| [x, -y, -z], false);
    assert_eq!(
        bored(&hits(&flipped, &settings()))[0]
            .finding
            .why
            .measured
            .as_deref(),
        Some("7.00 mm axial chip room")
    );
}

#[test]
fn missing_mesh_cannot_pass_clearance() {
    let mut b = part(30.0, 40.0, 8.0, false, false);
    for f in &mut b.faces {
        f.triangles.clear();
    }
    let h = hits(&b, &settings());
    assert_eq!(bored(&h).len(), 1);
    assert!(
        bored(&h)[0]
            .finding
            .why
            .measured
            .as_ref()
            .expect("measured")
            .contains("could not be measured")
    );
}

#[test]
fn explicit_bores_validate_and_old_settings_still_deserialize() {
    let b = part(30.0, 40.0, 0.0, false, false);
    for face in [0, 99] {
        let s = Settings {
            bored_holes: vec![face],
            ..Settings::default()
        };
        assert!(
            analyze("test", &b, &s)
                .expect_err("bad face")
                .contains("not the wall")
        );
    }
    let mut json = serde_json::to_value(Settings::default()).expect("settings");
    json.as_object_mut().expect("object").remove("bored_holes");
    assert!(
        serde_json::from_value::<Settings>(json)
            .expect("old settings")
            .bored_holes
            .is_empty()
    );
}

#[test]
fn a_through_cut_cannot_fix_excessive_boring_reach() {
    let b = part(30.0, 160.0, 0.0, false, false);
    let a = analyze("test", &b, &settings()).expect("analysis");
    let n = a
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == bore::RULE && f.severity == Severity::Costly)
        .expect("reach")
        + 1;
    let error = machinability::holefix::plan(
        &b,
        &a,
        &Mesh::from_brep(&b),
        n,
        machinability::holefix::Action::Through,
        &settings(),
    )
    .expect_err("reach cannot be fixed");
    assert!(error.contains("does not shorten"));
}

#[test]
fn mcp_rejects_invalid_bore_face_lists() {
    for value in [
        serde_json::json!([-1]),
        serde_json::json!([1.5]),
        serde_json::json!(["2"]),
        serde_json::json!(2),
    ] {
        let args = serde_json::json!({"bored_holes": value});
        assert!(
            machinability::mcp::settings_from(&args)
                .expect_err("invalid face list")
                .contains("bored_holes")
        );
    }
}

#[test]
fn cli_and_mcp_report_the_marked_example_with_its_pages_and_through_fix() {
    let b = part(30.0, 40.0, 0.0, false, false);
    let path = std::env::temp_dir().join(format!("bore-{}.brep.json", std::process::id()));
    std::fs::write(&path, serde_json::to_vec(&b).expect("json")).expect("write");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args([
            "analyze",
            path.to_str().expect("path"),
            "--bored-hole",
            "2",
            "--format",
            "json",
        ])
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let a: serde_json::Value = serde_json::from_slice(&out.stdout).expect("cli json");
    let f = a["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|f| f["rule_id"] == bore::RULE)
        .expect("bore");
    assert!(
        f["why"]["source"]["document"]
            .as_str()
            .expect("source")
            .ends_with("pp. 4.47, 4.52-4.53")
    );
    let analysis = analyze("test", &b, &settings()).expect("analyze");
    let n = analysis
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == bore::RULE)
        .expect("bore")
        + 1;
    let edit = machinability::holefix::plan(
        &b,
        &analysis,
        &Mesh::from_brep(&b),
        n,
        machinability::holefix::Action::Through,
        &settings(),
    )
    .expect("through fix");
    assert_eq!(edit.gone_rule, bore::RULE);
    let request = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"analyze_part","arguments":{"path":path,"bored_holes":[2]}}});
    let reply: serde_json::Value =
        serde_json::from_str(&machinability::mcp::handle(&request.to_string()).expect("reply"))
            .expect("json");
    assert_eq!(reply["result"]["isError"], false);
    assert!(reply.to_string().contains(bore::RULE));
    std::fs::remove_file(path).expect("remove");
}

/// A language that translates the through-hole fix keeps its action (CamCraftLabs#711): the
/// finding carries the translated fix, and the plan must still know it.
#[test]
fn a_translated_through_fix_is_still_offered() {
    let b = part(30.0, 40.0, 0.0, false, false);
    let analysis = analyze("test", &b, &settings()).expect("analyze");
    let english = analysis
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == bore::RULE)
        .expect("bore");
    assert!(bore::offers_through(english).expect("english"));
    let r = rules().expect("rules");
    let through = r.rules[bore::RULE]
        .suggestions
        .iter()
        .find(|g| g.when.as_deref() == Some(machinability::rules::THROUGH_HOLE))
        .expect("through fix");
    let prefix = format!("machinability.rule.{}.", bore::RULE);
    let (id, _) = data_ids::all()
        .into_iter()
        .find(|(id, en)| id.starts_with(&prefix) && id.ends_with(".fix") && *en == through.fix)
        .expect("through fix id");
    let texts = machinability::data_texts::RULE;
    let texts = findings::data_text::DataTexts {
        catalogs: data_ids::with_language("zz", &id, "Durchgangsloch machen."),
        ..texts
    };
    let mut translated = english.clone();
    for s in &mut translated.suggestions {
        if s.fix == through.fix {
            s.fix = "Durchgangsloch machen.".into();
        }
    }
    assert!(bore::offers_through_in(&texts, "zz", &translated).expect("zz"));
    // The English fix is not the zz finding's fix: the words must be the finding's language.
    assert!(!bore::offers_through_in(&texts, "zz", english).expect("zz"));
}

#[test]
fn unknown_method_keeps_chip_clearance_a_note() {
    let h = hits(&part(30.03, 40.0, 0.0, false, false), &Settings::default());
    assert_eq!(bored(&h)[0].finding.severity, Severity::Note);
}
