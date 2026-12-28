//! The check dialog's fields stand in the order of the work (CamCraftLabs#1505): the root keeps
//! the declared order, and each heading stands once, above the fields it names.
//! Provenance: our own tests against SolidCraft 0.75.0's plugin guide (`docs/plugins.md`,
//! "Field order and sections").

use moldability_plugin::manifest::manifest;
use moldability_plugin::options::check_schema;
use moldability_plugin::text::t;
use serde_json::Value;

/// The order of the work: the process first, the way to pull it, then one section after another.
const ORDER: [&str; 21] = [
    "process",
    "material",
    "pull",
    "pull_pick",
    "pull_xyz",
    "parting",
    "shutoff_faces",
    "machine",
    "gate",
    "measured_ratio",
    "gate_at",
    "hinge",
    "hinge_faces",
    "hardness",
    "side_actions",
    "snap_arms",
    "flow_leaders",
    "texture_faces",
    "texture_depth",
    "cosmetic_faces",
    "threads",
];

fn keys(schema: &Value) -> Vec<&str> {
    schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .map(String::as_str)
        .collect()
}

/// The root keeps the order the schema declares (CamCraftLabs#1505): the fields stand as they are
/// declared, not in the alphabetical order of their ids; **Process**, the first thing to choose,
/// stands first.
#[test]
fn the_fields_stand_in_the_order_of_the_work() {
    let schema = check_schema().expect("schema");
    assert_eq!(schema["x-solidcraft-field-order"], "declared");
    assert_eq!(keys(&schema), ORDER);
}

/// Each heading stands once, and its fields stand together (CamCraftLabs#1505: the heading "Mold"
/// had stood three times, with its fields apart).
#[test]
fn each_heading_stands_once() {
    let schema = check_schema().expect("schema");
    let mut seen: Vec<&str> = Vec::new();
    let mut last = "";
    for (name, field) in schema["properties"].as_object().expect("properties") {
        if let Some(heading) = field["x-solidcraft-section"].as_str() {
            assert!(!heading.is_empty(), "{name}");
            if heading != last {
                assert!(
                    !seen.contains(&heading),
                    "the heading {heading} stands twice"
                );
                seen.push(heading);
                last = heading;
            }
        }
    }
    assert_eq!(
        seen,
        [
            t("section.parting"),
            t("section.mold"),
            t("section.hinge"),
            t("section.rubber"),
            t("section.side_actions"),
            t("section.snap_arms"),
            t("section.walls"),
            t("section.texture"),
            t("section.finish"),
            t("section.threads"),
        ]
    );
}

/// The manifest keeps the declared order, so the dialogs of **Check moldability** and **Settings**
/// draw the fields in it: the serde_json `preserve_order` feature (CamCraftLabs#1505).
#[test]
fn the_manifest_keeps_the_order() {
    let m = manifest("1.2.3").expect("manifest");
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    for name in ["check", "settings"] {
        let e = entries.iter().find(|e| e["name"] == name).expect(name);
        assert_eq!(keys(&e["input_schema"]), ORDER, "{name}");
    }
}
