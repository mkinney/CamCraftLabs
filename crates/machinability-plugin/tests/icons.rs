//! The icons of the plugin's buttons (CamCraftLabs#1505): the workspace and every ribbon button
//! have an icon of their own, in SolidCraft's icon SVG subset and palette.
//! Provenance: our own tests against SolidCraft 0.75.0's plugin guide (`docs/plugins.md`,
//! "Icons and pictures") and its icon lint.

use machinability_plugin::manifest::{WORKSPACES, manifest};
use serde_json::Value;
use std::path::Path;

/// The icon palette's source colours (SolidCraft's icon palette, `docs/plugins.md`, "Icons and
/// pictures"): the colours the app's own icons wear.
const PALETTE: [&str; 6] = [
    "none", "#34465b", "#e2e8ef", "#b8c3cf", "#b9ddf8", "#236ead",
];

fn entries() -> Vec<Value> {
    manifest("1.2.3").expect("manifest")["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .clone()
}

/// Every entry with a button of its own: a ribbon slot of the Model tab, or a button of the
/// workspace's ribbon. Each has an icon of its own (CamCraftLabs#1505): without one, every button
/// shows the generic plugin icon.
#[test]
fn every_button_has_an_icon_of_its_own() {
    let workspace: Vec<&str> = WORKSPACES[0]
        .groups
        .iter()
        .flat_map(|(_, all)| all.iter().copied())
        .collect();
    let mut buttoned = Vec::new();
    for e in entries() {
        let name = e["name"].as_str().expect("name");
        let slot = e["slots"].as_array().is_some_and(|s| !s.is_empty());
        if slot || workspace.contains(&name) {
            let icon = e["input_schema"]["x-solidcraft-icon"]
                .as_str()
                .expect("icon");
            assert_eq!(icon, format!("icons/{name}.svg"), "{name}");
            buttoned.push(name.to_string());
        }
    }
    buttoned.sort();
    assert_eq!(
        buttoned,
        [
            "fix",
            "intent-edit",
            "log-save",
            "rate",
            "report-save",
            "settings",
            "show-jaws",
            "tap-confirm",
        ]
    );
}

/// Each icon file is in SolidCraft's SVG subset and palette, as its icon lint asks
/// (`docs/plugins.md`, "Icons and pictures"), and every icon the manifest names is a file here.
#[test]
fn the_icons_are_in_solidcrafts_svg_subset_and_palette() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
    let mut files = 0;
    for entry in std::fs::read_dir(&dir).expect("icons") {
        let path = entry.expect("icon file").path();
        let file = path
            .file_name()
            .expect("file name")
            .to_string_lossy()
            .to_string();
        let svg = std::fs::read_to_string(&path).expect("icon");
        files += 1;
        assert!(svg.len() <= 64 * 1024, "{file}");
        assert!(svg.contains(r#"viewBox="0 0 64 64""#), "{file}");
        for tag in svg.split('<').skip(1).filter(|t| !t.starts_with('/')) {
            let name = tag
                .split(|c: char| !c.is_ascii_alphanumeric())
                .next()
                .unwrap_or_default();
            assert!(
                ["svg", "title", "path", "circle"].contains(&name),
                "{file}: <{name}>"
            );
        }
        for paint in ["fill=\"", "stroke=\""] {
            for value in svg.split(paint).skip(1) {
                let colour = value.split('"').next().unwrap_or_default();
                assert!(PALETTE.contains(&colour), "{file}: {colour}");
            }
        }
    }
    assert_eq!(files, 8, "the icons of the eight buttons");
    for e in entries() {
        if let Some(icon) = e["input_schema"]["x-solidcraft-icon"].as_str() {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(icon);
            assert!(path.is_file(), "{icon}");
        }
    }
}

/// The workspace does not wear SolidCraft's Design workspace icon (CamCraftLabs#1505): it has an
/// icon of its own, a name of the host's icon set, not a path of the package.
#[test]
fn the_workspace_has_an_icon_of_its_own() {
    let [space] = WORKSPACES;
    assert_eq!(space.icon, "find_kinds");
    assert_ne!(space.icon, "ws_design");
    assert!(!space.icon.contains('/'), "{}", space.icon);
}
