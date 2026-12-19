//! Molded rubber (CamCraftLabs#619) through the page's own code: a lip seal and a grommet from the
//! STEP files of data/mold/test-parts, in both forms of the issue.

use moldability_web::{check_json, choices_json};
use serde_json::{Value, json};

fn step(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../data/mold/test-parts/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn run(name: &str, options: &Value) -> Value {
    let out: Value = serde_json::from_str(&check_json(
        &format!("{name}.step"),
        &step(name),
        &options.to_string(),
    ))
    .expect("answer");
    assert_eq!(out["ok"], true, "{name}: {}", out["error"]);
    out
}

fn rules(out: &Value) -> Vec<&str> {
    out["check"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect()
}

#[test]
fn the_page_checks_a_lip_seal_and_a_grommet_in_both_forms() {
    let seal = json!({ "process": "rubber", "pull": "+y" });
    assert!(rules(&run("rubber_seal_knife", &seal)).contains(&"RUBBER-KNIFE-EDGE"));
    assert!(!rules(&run("rubber_seal_flat", &seal)).contains(&"RUBBER-KNIFE-EDGE"));
    let grommet = json!({ "process": "rubber" });
    // A round lip: the page reads its cones from the STEP file.
    assert_eq!(
        rules(&run("rubber_ring_sliver", &grommet)),
        ["RUBBER-KNIFE-EDGE"]
    );
    assert!(rules(&run("rubber_ring_flat", &grommet)).is_empty());
    // The rounds of round parts: a torus at the tip of the lip, and one on the parting plane.
    assert_eq!(
        rules(&run("rubber_ring_round_020", &grommet)),
        ["RUBBER-KNIFE-EDGE"]
    );
    assert!(rules(&run("rubber_ring_round_025", &grommet)).is_empty());
    assert!(rules(&run("rubber_seal_round_020", &seal)).contains(&"RUBBER-KNIFE-EDGE"));
    assert!(!rules(&run("rubber_seal_round_025", &seal)).contains(&"RUBBER-KNIFE-EDGE"));
    let round = run("rubber_grommet_round", &grommet);
    assert_eq!(rules(&round), ["RUBBER-UNDERCUT", "RUBBER-PARTING-EDGE"]);
    let measured = &round["check"]["report"]["findings"][1]["why"]["measured"];
    assert_eq!(measured, "radius 1.00 mm on the parting line");
    assert_eq!(
        rules(&run("rubber_grommet_deep", &grommet)),
        ["RUBBER-HOLE"]
    );
    assert!(rules(&run("rubber_grommet_ok", &grommet)).is_empty());
}

#[test]
fn the_page_lists_the_process_its_checks_and_takes_a_hardness() {
    let out = run(
        "rubber_grommet_ok",
        &json!({ "process": "rubber", "hardness": 50 }),
    );
    assert_eq!(out["check"]["process"], "rubber");
    let checks = out["check"]["checks"].as_array().expect("checks");
    assert!(
        checks.iter().any(|c| c == "Knife edge that tears"),
        "{checks:?}"
    );
    let all: Value = serde_json::from_str(&choices_json()).expect("choices");
    let rubber = all["processes"]
        .as_array()
        .expect("processes")
        .iter()
        .find(|p| p["id"] == "rubber")
        .expect("rubber");
    assert_eq!(rubber["materials"][0]["id"], "rubber");
    // An impossible hardness, and one for a process that does not read it, are refused.
    for bad in [
        json!({ "process": "rubber", "hardness": 0 }),
        json!({ "process": "rubber", "hardness": 101 }),
        json!({ "hardness": 50 }),
    ] {
        let out: Value = serde_json::from_str(&check_json(
            "rubber_grommet_ok.step",
            &step("rubber_grommet_ok"),
            &bad.to_string(),
        ))
        .expect("answer");
        assert_eq!(out["ok"], false, "{bad}");
        assert!(
            out["error"]
                .as_str()
                .is_some_and(|e| e.contains("hardness")),
            "{bad}"
        );
    }
}
