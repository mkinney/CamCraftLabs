//! The manifest: the entries, the commands (none in a permission group) and the texts from the
//! catalog. CamCraftLabs#742.

use make_parametric_plugin::{manifest, text};
use serde_json::json;

#[test]
fn the_manifest_names_each_entry_and_the_commands_it_calls() {
    let m = manifest::manifest("0.1.0").expect("manifest");
    assert_eq!(m["id"], "make-parametric");
    assert_eq!(m["name"], "Make Parametric");
    assert_eq!(m["min_host_version"], "0.67.0");
    assert_eq!(
        m["updates"],
        json!({"github": "mkinney/solidcraft-make-parametric"})
    );
    let names: Vec<&str> = m["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|e| e["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["scan", "apply", "tick", "rename", "tidy", "tidy-apply"]
    );
    // SolidCraft's `plugin check` takes 1 to 64 lowercase letters, digits and dashes (#1007).
    for name in &names {
        let ok = (1..=64).contains(&name.len())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        assert!(ok, "entry name `{name}`");
    }
    assert_eq!(
        m["runtime"]["commands"],
        json!([
            "document.inspect",
            "parameters.list",
            "sketch.inspect",
            "timeline.inspect",
            "parameters.add",
            "parameters.change",
            "timeline.rename",
            "timeline.group"
        ])
    );
    // No permission group, no folder, no network: nothing for the install screen to ask.
    assert!(m["runtime"].get("permissions").is_none());
    // The limits are within SolidCraft 0.67.0's default ceilings: nothing to approve there either.
    assert_eq!(
        m["runtime"]["limits"],
        json!({"fuel": 20_000_000_000_u64, "memory_mib": 128, "deadline_ms": 30_000, "host_calls": 256})
    );
    let description = m["description"].as_str().expect("description");
    assert!(description.len() <= 240 && !description.contains('\n'));
    assert_eq!(
        m["runtime"]["entries"][0]["slots"][0]["label"],
        "Make Parametric"
    );
    // The panel is the one panel.rs declares.
    assert_eq!(
        m["runtime"]["ui"],
        make_parametric_plugin::panel::declarations()
    );
}

#[test]
fn each_entry_has_a_title_and_a_text_for_agents() {
    let m = manifest::manifest("0.1.0").expect("manifest");
    for e in m["runtime"]["entries"].as_array().expect("entries") {
        let schema = &e["input_schema"];
        assert_eq!(schema["x-solidcraft-icon"], manifest::ICON);
        assert!(schema["title"].as_str().is_some_and(|t| !t.is_empty()));
        assert!(
            schema["description"]
                .as_str()
                .is_some_and(|t| !t.is_empty())
        );
    }
    let apply = &m["runtime"]["entries"][1]["input_schema"]["properties"];
    assert_eq!(apply["groups"]["type"], "array");
    let rename = &m["runtime"]["entries"][3]["input_schema"]["properties"];
    assert_eq!(rename["name"]["type"], "string");
}

#[test]
fn the_workshop_summary_is_one_line_of_at_most_160_characters() {
    // The Workshop's limit for a card (tangency-labs/workshop-docs, docs/manifest.md).
    let summary = text::t(manifest::WORKSHOP_SUMMARY);
    assert!((4..=160).contains(&summary.chars().count()), "{summary}");
    assert!(!summary.contains('\n'));
}

#[test]
fn the_icon_is_in_solidcrafts_svg_subset_and_palette() {
    // SolidCraft leaves out an icon that breaks its rules (docs/plugins.md, "Icons and pictures",
    // and its icon lint): the 64 x 64 view box, and here only paths in the palette's colours.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(manifest::ICON);
    let svg = std::fs::read_to_string(&path).expect("icon");
    assert!(svg.len() <= 64 * 1024);
    assert!(svg.contains(r#"viewBox="0 0 64 64""#));
    for tag in svg.split('<').skip(1).filter(|t| !t.starts_with('/')) {
        let name = tag
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or_default();
        assert!(["svg", "title", "path"].contains(&name), "<{name}>");
    }
    let palette = [
        "none", "#34465b", "#e2e8ef", "#b8c3cf", "#b9ddf8", "#236ead",
    ];
    for paint in ["fill=\"", "stroke=\""] {
        for value in svg.split(paint).skip(1) {
            let colour = value.split('"').next().unwrap_or_default();
            assert!(palette.contains(&colour), "{colour}");
        }
    }
}
