//! The plugin's workspace: a ribbon for the actions that are seldom used, beside the panel.
//! Provenance: our own tests against SolidCraft 0.75.0's plugin guide (`docs/plugins.md`).

use machinability_plugin::manifest::{WORKSPACES, entry_text, manifest};
use machinability_plugin::text::t;
use serde_json::Value;

/// The workspace's ribbon has what is seldom used: each entry is one of the manifest, has no
/// second button in the Model tab without a label, and a press on one without fields runs it at
/// once, with no box that only asks for OK.
#[test]
fn the_workspace_has_the_actions_that_are_seldom_used() {
    let m = manifest("1.2.3").expect("manifest");
    let ui = &m["runtime"]["ui"];
    let w = &ui["workspaces"][0];
    assert_eq!(ui["workspaces"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        (&w["id"], &w["name"]),
        (&"machinability".into(), &"Machinability".into())
    );
    assert_eq!(w["panels"][0][1][0], ui["panels"][0]["id"]);
    let [space] = WORKSPACES;
    let groups: Vec<(&str, Vec<&str>)> = space
        .groups
        .iter()
        .map(|(name, all)| {
            (
                t(name),
                all.iter().map(|e| entry_text(e).expect(e).0).collect(),
            )
        })
        .collect();
    let setup = vec!["Settings", "Edit intent", "Confirm threads", "Show jaws"];
    let save = vec!["Export report", "Save the log to a file"];
    assert_eq!(groups, [("Set up", setup), ("Save", save)]);
    for name in space.groups.iter().flat_map(|(_, all)| *all) {
        let all = entries(&m);
        let e = all.iter().find(|e| e["name"] == *name).expect(name);
        assert!(
            e["model_group"] == false || e.get("slots").is_some(),
            "{name}"
        );
    }
    for e in entries(&m) {
        let schema = &e["input_schema"];
        let empty = schema["properties"]
            .as_object()
            .is_some_and(|p| p.is_empty());
        assert_eq!(
            schema["x-solidcraft-dialog"] == false,
            empty,
            "{}",
            e["name"]
        );
    }
}

fn entries(m: &Value) -> Vec<Value> {
    let all = m["runtime"]["entries"].as_array();
    all.expect("entries").clone()
}
