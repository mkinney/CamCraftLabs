//! The version that the release tags. Provenance: our own code.

use machinability_plugin::manifest::manifest;

/// The tag of a release must be the manifest's version (publish.py), and its notes are the section
/// of that version in CHANGELOG.md. v0.6.0 is CamCraftLabs#1270; the one before it, v0.5.0, was
/// CamCraftLabs#1206.
#[test]
fn the_version_is_the_one_to_release() {
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(version, "0.6.0");
    assert_eq!(manifest(version).expect("manifest")["version"], version);
    let log = include_str!("../CHANGELOG.md");
    let newest = log
        .lines()
        .filter_map(|l| l.strip_prefix("## [")?.split_once(']'))
        .map(|(v, _)| v)
        .find(|v| *v != "Unreleased");
    assert_eq!(newest, Some(version));
}
