//! The plugin's README names the presses with a nozzle seat, those that **Make mold** can size a sprue
//! for, as the plugin's own list has them (CamCraftLabs#1672). Original test.

#[test]
fn the_readme_names_the_presses_with_a_nozzle_seat() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../release/solidcraft-moldability/repo/README.md"
    );
    let readme = std::fs::read_to_string(path).expect("the README");
    let flat = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    let seated = mold::make_feed::seated(&mold::data::machines().expect("machines"));
    assert!(!seated.is_empty());
    let want = format!(
        "These presses have one: {}. With every other press **Make mold** stays grey",
        seated.join(", ")
    );
    assert!(flat.contains(&want), "the README does not say: {want}");
}
