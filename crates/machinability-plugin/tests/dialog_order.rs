//! The rating dialog's fields stand in the order of the work (CamCraftLabs#1505): the root keeps
//! the declared order, and each heading stands once, above the fields it names.
//! Provenance: our own tests against SolidCraft 0.75.0's plugin guide (`docs/plugins.md`,
//! "Field order and sections").

use machinability_plugin::manifest::manifest;
use machinability_plugin::options::rate_schema;
use machinability_plugin::text::t;
use serde_json::Value;

/// The order of the work: what to make first, then one section after another, the log last.
const ORDER: [&str; 19] = [
    "material",
    "coolant",
    "directions",
    "hardened",
    "own",
    "prototype",
    "vise_width",
    "language",
    "requirement",
    "tool_min_radius",
    "stock",
    "stock_x",
    "stock_y",
    "stock_z",
    "travel",
    "travel_x",
    "travel_y",
    "travel_z",
    "verbose",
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
/// declared, not in the alphabetical order of their ids.
#[test]
fn the_fields_stand_in_the_order_of_the_work() {
    let schema = rate_schema().expect("schema");
    assert_eq!(schema["x-solidcraft-field-order"], "declared");
    assert_eq!(keys(&schema), ORDER);
}

/// Each heading stands once (CamCraftLabs#1505: "Mold" had stood three times). SolidCraft draws
/// one above every field that has the key, also when the field before has the same, so one field
/// of each section has it, and that field always shows.
#[test]
fn each_heading_stands_once() {
    let schema = rate_schema().expect("schema");
    let mut seen: Vec<&str> = Vec::new();
    for (name, field) in schema["properties"].as_object().expect("properties") {
        if let Some(heading) = field["x-solidcraft-section"].as_str() {
            assert!(!heading.is_empty(), "{name}");
            assert!(
                !seen.contains(&heading),
                "{name}: the heading {heading} stands twice"
            );
            assert!(
                field.get("x-solidcraft-visible-when").is_none(),
                "{name}: the heading {heading} would go with its field"
            );
            seen.push(heading);
        }
    }
    assert_eq!(
        seen,
        [
            t("section.requirement"),
            t("section.tool"),
            t("section.stock"),
            t("section.travel"),
            t("section.log"),
        ]
    );
}

/// The manifest keeps the declared order, so the dialogs of **Check part** and **Settings** draw
/// the fields in it: the serde_json `preserve_order` feature (CamCraftLabs#1505).
#[test]
fn the_manifest_keeps_the_order() {
    let m = manifest("1.2.3").expect("manifest");
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let rate = entries.iter().find(|e| e["name"] == "rate").expect("rate");
    assert_eq!(keys(&rate["input_schema"]), ORDER);
}
