//! What the moldability plugin's README must say (CamCraftLabs#371). Original test.

use super::part_rules::{mold_part_rules, texts};
use super::{AT, read, read_root};

#[test]
fn the_moldability_readme_has_what_the_issue_asks() {
    // CamCraftLabs#371: install steps, what each check means, limits, and an About section.
    AT.with(|a| a.set(1));
    let readme = read("repo/README.md");
    for heading in [
        "## Install",
        "## Use it",
        "## What each check means",
        "## Limits",
        "## About",
    ] {
        assert!(readme.contains(&format!("\n{heading}\n")), "{heading}");
    }
    assert!(readme.contains("**Preferences > Plugins**"));
    // The button's name in every SolidCraft build the plugin supports except the Mac App
    // Store build (CamCraftLabs#307), and that minimum (CamCraftLabs#431: the words stand
    // beside the screenshots).
    assert!(readme.contains("**Install from URL…**"));
    // The Mac App Store exception carries its source, as the machinability guide's does
    // (CamCraftLabs#307): the moldability guide has no Install section, so the README, the
    // plugin's only install guide, carries the exception (CamCraftLabs#431).
    for source in ["Mac App Store", "2.5.2", "from_addresses()", "0.52.0"] {
        assert!(readme.contains(source), "{source}");
    }
    let manifest = read_root("crates/moldability-plugin/src/manifest.rs");
    let min = manifest
        .split_once("MIN_HOST_VERSION: &str = \"")
        .and_then(|(_, rest)| rest.split('"').next())
        .expect("MIN_HOST_VERSION");
    assert!(
        readme.contains(&format!("You need SolidCraft {min} or later")),
        "{min}"
    );
    // Every rule the injection check fires, and every CAST-* part rule, is explained. A rule that
    // waits for a release is in a changelog fragment, and its row comes with that release
    // (CamCraftLabs#695).
    let waiting = texts("crates/moldability-plugin/changelog.d");
    for rule in mold_part_rules() {
        assert!(
            readme.contains(&format!("`{rule}`")) || waiting.iter().any(|(_, t)| t.contains(&rule)),
            "{rule}"
        );
    }
    for name in [
        "github.com/NeoTech/Camcraft",
        "NeoTech",
        "solidcraft.io",
        "Tangency",
        "independent",
        "https://labs.craftydevs.org/moldability/",
    ] {
        assert!(readme.contains(name), "{name}");
    }
    // Make mold (CamCraftLabs#576) makes the simple mold of `mold make` only.
    assert!(readme.contains("**Make\nmold**"));
    assert!(readme.contains("It does not make a mold with slides"));
}
