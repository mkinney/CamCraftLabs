//! The manifest: the entries, the commands (none in a permission group) and the texts from the
//! catalog. CamCraftLabs#742.

use make_parametric_plugin::manifest;
use serde_json::json;

#[test]
fn the_manifest_names_each_entry_and_the_commands_it_calls() {
    let m = manifest::manifest("0.1.0").expect("manifest");
    assert_eq!(m["id"], "make-parametric");
    assert_eq!(m["name"], "Make Parametric");
    assert_eq!(m["min_host_version"], "0.67.0");
    let names: Vec<&str> = m["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|e| e["name"].as_str())
        .collect();
    assert_eq!(names, ["scan", "apply", "tick", "rename"]);
    assert_eq!(
        m["runtime"]["commands"],
        json!([
            "document.inspect",
            "parameters.list",
            "sketch.inspect",
            "timeline.inspect",
            "parameters.add",
            "parameters.change"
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
