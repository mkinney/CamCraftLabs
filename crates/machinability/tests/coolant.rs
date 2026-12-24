//! MACH-COOLANT and the coolant setting (CamCraftLabs#290): the material's coolant need against
//! the machine's coolant, the deep holes and pockets that the finding lists, the severity from the
//! source, and the CLI, MCP and settings inputs.

mod common;

use common::data;
use findings::Severity;
use machinability::coolant::{self, Coolant};
use machinability::{Settings, analyze_file, material};

fn with(material: &str, coolant: Coolant) -> Settings {
    Settings {
        material: material.into(),
        coolant,
        ..Settings::default()
    }
}

fn coolant_findings(part: &str, s: &Settings) -> Vec<findings::Finding> {
    analyze_file(&data(part), s)
        .expect("analyze")
        .report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "MACH-COOLANT")
        .collect()
}

#[test]
fn the_default_is_flood_and_raises_nothing() {
    assert_eq!(Settings::default().coolant, Coolant::Flood);
    for id in material::ids().expect("ids") {
        let s = with(&id, Coolant::Flood);
        assert!(
            coolant_findings("parts/deep_hole.brep.json", &s).is_empty(),
            "{id}"
        );
    }
    let a = analyze_file(&data("parts/clean.brep.json"), &Settings::default()).expect("analyze");
    assert_eq!(a.coolant, Coolant::Flood);
    assert_eq!(a.score, 100.0);
}

#[test]
fn every_material_has_a_coolant_need_with_a_source() {
    for id in material::ids().expect("ids") {
        let (_, m) = material::lookup(&id).expect("material");
        let n = &m.coolant;
        assert!(!n.why.trim().is_empty(), "{id}: why");
        assert!(
            n.source.contains("MH 28e") || n.source.contains("MMC"),
            "{id}: a book that was read: {}",
            n.source
        );
        assert!(
            n.source.contains("p. ") || n.source.contains("pp. "),
            "{id}"
        );
    }
    // the issue's examples: stainless, titanium and nickel alloys need flood; aluminium mist;
    // plastics air
    let need = |id: &str| material::lookup(id).expect(id).1.coolant.need;
    for id in [
        "stainless-303",
        "stainless-304",
        "stainless-316",
        "stainless-17-4ph",
        "titanium-6al4v",
        "inconel-718",
        "inconel-625",
    ] {
        assert_eq!(need(id), Coolant::Flood, "{id}");
    }
    assert_eq!(need("aluminum-6061"), Coolant::Mist);
    assert_eq!(need("aluminum-7075"), Coolant::Mist);
    for id in ["acetal", "nylon", "peek", "polycarbonate", "ptfe"] {
        assert_eq!(need(id), Coolant::Air, "{id}");
    }
}

#[test]
fn the_materials_of_289_get_the_need_of_their_source() {
    // CamCraftLabs#289 materials, from MH 28e pp. 387-388, 598, 600, 1115-1118, 1126-1127
    let need = |id: &str| material::lookup(id).expect(id).1.coolant.clone();
    for id in ["aluminum-6063", "aluminum-2024", "aluminum-cast-a356"] {
        let n = need(id);
        assert_eq!((n.need, n.tool_life_only), (Coolant::Mist, false), "{id}");
    }
    for id in [
        "bronze-c932",
        "copper-c110",
        "steel-a36",
        "tool-steel-o1",
        "tool-steel-a2",
    ] {
        let n = need(id);
        assert_eq!((n.need, n.tool_life_only), (Coolant::Mist, true), "{id}");
    }
    // cast iron is ordinarily machined dry; the wood pages name no cutting fluid
    for id in ["cast-iron-gray", "softwood", "plywood", "mdf", "hardwood"] {
        assert_eq!(need(id).need, Coolant::Dry, "{id}");
        let s = with(id, Coolant::Dry);
        assert!(
            coolant_findings("parts/deep_hole.brep.json", &s).is_empty(),
            "{id}"
        );
    }
    for id in [
        "hdpe-uhmw",
        "acrylic",
        "abs",
        "pvc",
        "g10-fr4",
        "phenolic",
        "carbon-fibre",
    ] {
        assert_eq!(need(id).need, Coolant::Air, "{id}");
    }
    // a dry machine on G10 gets the costly finding with its page
    let f = coolant_findings("parts/deep_hole.brep.json", &with("g10-fr4", Coolant::Dry));
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].severity, Severity::Costly);
}

#[test]
fn stainless_on_a_mist_machine_is_costly_and_lists_the_deep_hole() {
    let f = coolant_findings(
        "parts/deep_hole.brep.json",
        &with("stainless-304", Coolant::Mist),
    );
    assert_eq!(f.len(), 1, "{f:?}");
    let f = &f[0];
    assert_eq!(f.severity, Severity::Costly);
    f.validate().expect("complete finding");
    assert!(
        f.what.contains("wants flood, the machine has mist"),
        "{}",
        f.what
    );
    assert!(f.why.text.contains("hole D"), "{}", f.why.text);
    assert!(f.why.text.contains("Deep holes and pockets suffer first"));
    assert!(f.why.text.contains("MH 28e p. 1115"), "{}", f.why.text);
    assert_eq!(f.why.measured.as_deref(), Some("machine coolant: mist"));
    assert_eq!(f.why.limit.as_deref(), Some("flood or more"));
    assert_eq!(f.suggestions.len(), 5);
    let a = analyze_file(
        &data("parts/deep_hole.brep.json"),
        &with("stainless-304", Coolant::Mist),
    )
    .expect("analyze");
    let mark = a
        .marks
        .iter()
        .find(|m| m.rule_id == "MACH-COOLANT")
        .expect("mark");
    assert!(!mark.faces.is_empty(), "the hole's faces are marked");
    assert!(a.deductions.iter().any(|d| d.rule_id == "MACH-COOLANT"));
}

#[test]
fn a_source_that_names_only_tool_life_makes_a_note() {
    let f = coolant_findings(
        "parts/deep_hole.brep.json",
        &with("steel-1018", Coolant::Dry),
    );
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].severity, Severity::Note);
    assert!(f[0].why.text.contains("mainly shortens the tool life"));
}

#[test]
fn the_machine_meets_or_beats_the_need_and_nothing_is_raised() {
    let s = with("aluminum-6061", Coolant::Mist);
    assert!(coolant_findings("parts/deep_hole.brep.json", &s).is_empty());
    let s = with("acetal", Coolant::Air);
    assert!(coolant_findings("parts/deep_hole.brep.json", &s).is_empty());
    let s = with("aluminum-6061", Coolant::Air);
    assert_eq!(coolant_findings("parts/deep_hole.brep.json", &s).len(), 1);
}

#[test]
fn a_part_without_deep_features_names_the_whole_part() {
    let f = coolant_findings(
        "parts/clean.brep.json",
        &with("titanium-6al4v", Coolant::Dry),
    );
    assert_eq!(f.len(), 1);
    assert!(
        f[0].why.text.contains("no hole deeper than 3 x D"),
        "{}",
        f[0].why.text
    );
    assert_eq!(
        f[0].location.detail.as_deref(),
        Some("whole part (the work material and the machine's coolant)")
    );
}

#[test]
fn a_deep_pocket_is_listed_against_the_tool_diameter() {
    // deep_slot's floor is deeper than 2 x a 6 mm tool
    let s = with("inconel-718", Coolant::Air);
    let rules = machinability::rules::rules().expect("rules");
    let b = machinability::reader::load(&data("parts/deep_slot.brep.json")).expect("load");
    let mesh = machinability::geom::Mesh::from_brep(&b);
    let acc = machinability::access::compute(&mesh, &s);
    let deep = coolant::deep_features(&rules, &b, &mesh, &acc, &s);
    assert!(
        deep.iter().any(|f| f.text.starts_with("pocket floor face")),
        "{deep:?}"
    );
    // a tool large enough makes the same pocket shallow for chips
    let big = Settings {
        tool_min_radius: 50.0,
        ..s.clone()
    };
    let acc = machinability::access::compute(&mesh, &big);
    assert!(
        coolant::deep_features(&rules, &b, &mesh, &acc, &big)
            .iter()
            .all(|f| !f.text.starts_with("pocket")),
    );
}

#[test]
fn the_cli_takes_coolant_and_refuses_a_bad_one() {
    let run = |extra: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .arg("analyze")
            .arg(data("parts/deep_hole.brep.json"))
            .args(["--material", "titanium-6al4v", "--format", "json"])
            .args(extra)
            .output()
            .expect("run the CLI")
    };
    let out = run(&["--coolant", "none"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let a: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(a["coolant"], "none");
    let rules: Vec<&str> = a["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(rules.contains(&"MACH-COOLANT"), "{rules:?}");
    // the machine data names no coolant, so --machine leaves the given one
    let out = run(&["--coolant", "mist", "--machine", "tormach-770mx"]);
    let a: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(a["coolant"], "mist");
    let bad = run(&["--coolant", "oil"]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("flood, mist, air or none"));
}

#[test]
fn the_mcp_input_and_the_settings_json_take_the_coolant() {
    let s = machinability::mcp::settings_from(&serde_json::json!({"coolant": "air"})).expect("s");
    assert_eq!(s.coolant, Coolant::Air);
    let s = machinability::mcp::settings_from(&serde_json::json!({"machine": "tormach-770mx"}))
        .expect("s");
    // the machine data names no coolant yet, so the default stays
    assert_eq!(s.coolant, Coolant::Flood);
    let e =
        machinability::mcp::settings_from(&serde_json::json!({"coolant": "oil"})).expect_err("bad");
    assert!(e.contains("flood, mist, air or none"), "{e}");
    let old: Settings = serde_json::from_str(
        &serde_json::to_string(&Settings::default())
            .expect("json")
            .replace(",\"coolant\":\"flood\"", ""),
    )
    .expect("settings without a coolant still read");
    assert_eq!(old.coolant, Coolant::Flood);
}
