//! The Settings and the saved report say which languages are machine translated and not reviewed by
//! a native speaker (CamCraftLabs#1633).
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use moldability_plugin::options::{check_schema, settings};
use moldability_plugin::page::html;
use moldability_plugin::text::{LANGUAGES, REVIEWED};
use plugin_panel::notice::{MARK, NOTICE, language_field, unreviewed};
use serde_json::json;

/// The dialog has the shared field with this plugin's languages: each choice has the mark while its
/// own language is unreviewed. What a mixed set shows is in crates/plugin-panel/tests/notice.rs.
#[test]
fn each_unreviewed_language_of_the_settings_has_the_mark() {
    let schema = check_schema().expect("schema");
    let language = &schema["properties"]["language"];
    let shared = language_field(LANGUAGES, REVIEWED);
    assert_eq!(language["oneOf"], shared["oneOf"]);
    assert_eq!(language.get("description"), shared.get("description"));
    let choices = language["oneOf"].as_array().expect("choices");
    assert_eq!(choices.len(), LANGUAGES.len() + 1);
    for choice in choices {
        let tag = choice["const"].as_str().expect("tag");
        let title = choice["title"].as_str().expect("title");
        assert_eq!(title.ends_with(MARK), unreviewed(tag, REVIEWED), "{title}");
    }
}

/// The saved report of `name` in `language`, as the plugin makes it: the run that checks speaks
/// the language, and the report of the run is made inside the run (component.rs).
fn report(name: &str, language: &str) -> String {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    with_language(language, || {
        let s = settings(&json!({})).expect("settings");
        let checked =
            moldability_plugin::check(&step, &s, &["Body1".to_string()], &[]).expect("check");
        html(&checked)
    })
}

/// The saved report says it too: the sentence stands for an unreviewed language that the check
/// speaks and not for English, the language the texts were written in.
#[test]
fn the_report_says_it_in_the_language_of_the_check() {
    for tag in ["de", "fr", "en"] {
        let says = report("draft", tag).contains(NOTICE);
        assert_eq!(says, unreviewed(tag, REVIEWED), "{tag}");
    }
}
