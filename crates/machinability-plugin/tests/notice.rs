//! The Settings and the saved report say that the languages beside English are machine translated
//! and no native speaker has reviewed them (CamCraftLabs#1633).
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::options::rate_schema;
use machinability_plugin::page::html;
use machinability_plugin::rate;
use machinability_plugin::text::{LANGUAGES, REVIEWED};
use plugin_panel::notice::NOTICE;
use serde_json::json;

/// The dialog of the Settings says the sentence while any offered language has no native
/// speaker's review. No catalog says it today, so the sentence stands for all of them.
#[test]
fn the_language_field_says_that_the_languages_are_machine_translated() {
    assert!(
        REVIEWED.is_empty(),
        "a catalog says it was reviewed; the tests of the notice must say what happens then"
    );
    let schema = rate_schema().expect("schema");
    let language = &schema["properties"]["language"];
    assert_eq!(language["description"], json!(NOTICE));
    // Every language the Settings offer is one the sentence speaks of.
    assert!(!LANGUAGES.is_empty());
}

/// The saved report of `name` in `language`, as the plugin makes it: the run that rates speaks
/// the language, and the report of the run is made inside the run (component.rs).
fn report(name: &str, language: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    with_language(language, || {
        let rated = rate(&text, &Settings::default(), &["Body1".into()], &[]).expect("rate");
        html(&rated)
    })
}

/// The saved report says it too: the sentence stands for a language the check speaks and not for
/// English, the language the texts were written in.
#[test]
fn the_report_says_it_in_the_language_of_the_check() {
    let german = report("deep_hole", "de");
    assert!(german.contains(NOTICE), "the German report says it");
    let english = report("deep_hole", "en");
    assert!(!english.contains(NOTICE), "the English report does not");
}
