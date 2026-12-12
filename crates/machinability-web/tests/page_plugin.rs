//! The page's plugin section links the plugin README's install steps (CamCraftLabs#319: "Same
//! text linked from the web page's plugin section"). Our own test; it reads web/index.html and
//! the README template of the plugin release.

const PAGE: &str = include_str!("../web/index.html");
const README: &str = include_str!("../../../release/solidcraft-machinability/repo/README.md");
const INSTALL: &str = "https://github.com/mkinney/solidcraft-machinability#install-in-solidcraft";

/// The text of `<section id="plugin">`.
fn plugin_section() -> &'static str {
    let start = PAGE
        .find("<section id=\"plugin\">")
        .unwrap_or_else(|| panic!("index.html has no <section id=\"plugin\">"));
    let end = PAGE[start..]
        .find("</section>")
        .unwrap_or_else(|| panic!("the plugin section is not closed"));
    &PAGE[start..start + end]
}

#[test]
fn the_plugin_section_links_the_readme_install_steps() {
    let section = plugin_section();
    assert!(
        section.contains(&format!(
            "<a href=\"{INSTALL}\" rel=\"noopener noreferrer\">"
        )),
        "{section}"
    );
    assert!(section.contains("SolidCraft 0.60.2 or later"), "{section}");
    assert!(
        // The site check (scripts/site/check_site.py) allows github.com, not solidcraft.io.
        section.contains(
            "<a href=\"https://github.com/tangency-labs/solidcraft\" rel=\"noopener noreferrer\">"
        ),
        "{section}"
    );
}

#[test]
fn the_link_target_is_a_readme_heading() {
    // GitHub's anchor for "## Install in SolidCraft" is #install-in-solidcraft.
    let anchor = INSTALL.rsplit('#').next().unwrap_or_default();
    let found = README
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .any(|h| h.to_lowercase().replace(' ', "-") == anchor);
    assert!(found, "README.md has no heading for #{anchor}");
}

#[test]
fn the_readme_points_back_to_this_page_with_its_address() {
    assert!(README.contains("[web]: https://labs.craftydevs.org/machinability/\n"));
    // The page moved to its own host (CamCraftLabs#338); the old address only redirects.
    assert!(!README.contains("craftydevs.org/camcraft/labs/"));
}
