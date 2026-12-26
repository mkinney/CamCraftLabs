//! "Apply fix" on an upright inside corner that is open on two sides (CamCraftLabs#1356): the
//! page rounds the inside of an L outline and the corners between crossed ribs, and the changed
//! STEP then has no sharp corner.
//! Provenance: our own parts (tools/solidcraft-parts/other-ways), against the page's own check.

use machinability_web::fix_json;
use serde_json::Value;

#[test]
fn the_page_rounds_an_open_corner() {
    for (part, corners, rest) in [
        // The outline is 60 mm thick: its round is right, and deep for the tool that cuts it.
        ("thick_outline", 1, &["MACH-DEEP-RADIUS"][..]),
        ("ribbed_flange", 4, &[]),
    ] {
        let path = format!(
            "{}/../../data/machinability/other-ways/{part}.step",
            env!("CARGO_MANIFEST_DIR")
        );
        let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let answer = fix_json(
            &format!("{part}.step"),
            &step,
            r#"{ "rule": "MACH-SHARP-CORNER" }"#,
        );
        let v: Value = serde_json::from_str(&answer).expect("JSON answer");
        assert_eq!(v["ok"], true, "{part}: {}", v["error"]);
        assert_eq!(v["outcome"]["corners"], corners, "{part}");
        let left: Vec<&str> = v["analysis"]["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .filter_map(|f| f["rule_id"].as_str())
            .collect();
        assert_eq!(left, rest, "{part}");
    }
}
