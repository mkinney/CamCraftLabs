//! The check dialog's fields stand in the order of the work (CamCraftLabs#1505): the root keeps
//! the declared order, and each heading stands once, above the fields it names.
//! Provenance: our own tests against SolidCraft 0.75.0's plugin guide (`docs/plugins.md`,
//! "Field order and sections").

use moldability_plugin::manifest::manifest;
use moldability_plugin::options::check_schema;
use moldability_plugin::text::t;
use serde_json::Value;

/// The order of the work: the process first, the way to pull it, then one section after another.
const ORDER: [&str; 49] = [
    "process",
    "material",
    "pull",
    "pull_pick",
    "pull_xyz",
    "language",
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
    // The silicone mold check (CamCraftLabs#961): its materials, then how it is poured.
    "silicone",
    "backing",
    "silicone_viscosity",
    "silicone_pot_life",
    "silicone_density",
    "label_weight",
    "label_volume",
    "elongation",
    "modulus",
    "backing_elongation",
    "cast_viscosity",
    "cast_pot_life",
    "cast_density",
    "pressure",
    "vacuum",
    "vacuum_time",
    "room",
    "box_height",
    "box_length",
    "box_width",
    "silicone_over",
    "fill_up",
    "vacuum_in_box",
    "vibration",
    "off_board",
    "all_directions",
    "silicone_filled",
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

/// Each heading stands once (CamCraftLabs#1505: "Mold" had stood three times). SolidCraft draws
/// one above every field that has the key, also when the field before has the same, so one field
/// of each section has it, and that field always shows.
#[test]
fn each_heading_stands_once() {
    let schema = check_schema().expect("schema");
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
            t("section.silicone"),
            t("section.silicone_pour"),
        ]
    );
}

/// The manifest keeps the declared order, so the dialogs of **Check moldability** and **Settings**
/// draw the fields in it: the serde_json `preserve_order` feature (CamCraftLabs#1505).
#[test]
fn the_manifest_keeps_the_order() {
    let m = manifest("1.2.3").expect("manifest");
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let check = entries
        .iter()
        .find(|e| e["name"] == "check")
        .expect("check");
    assert_eq!(keys(&check["input_schema"]), ORDER);
}
