//! Casting junction catalog regressions for #711.
//! Provenance: our existing CAST-JUNCTION wording and catalog test helpers.
#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;
mod markup;

use mold::catalog::CATALOGS;

#[test]
fn junction_display_text_is_only_in_the_catalog() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let path = code_text::sources(&root)
        .into_iter()
        .find(|p| p.ends_with("cast_junction.rs"))
        .expect("junction source");
    let source = std::fs::read_to_string(path).expect("source");
    let inline: Vec<_> = code_text::literals(&source)
        .into_iter()
        .filter(|(_, text)| markup::is_text(text))
        .collect();
    assert!(inline.is_empty(), "inline display text: {inline:?}");
}

#[test]
fn junction_messages_fall_back_to_english() {
    let entries: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("cast_junction."))
        .collect();
    assert_eq!(entries.len(), 16);
    for (id, english) in entries {
        for language in ["", "unknown", "xx"] {
            assert_eq!(CATALOGS.text(language, id), *english, "{id}");
        }
    }
}
