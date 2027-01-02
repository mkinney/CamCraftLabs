//! The Settings and the saved report say which languages are machine translated and not reviewed by
//! a native speaker (CamCraftLabs#1633).
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::make_it;
use machinability_plugin::options::rate_schema;
use machinability_plugin::page::html;
use machinability_plugin::rate;
use machinability_plugin::text::{LANGUAGES, REVIEWED};
use plugin_panel::notice::{MARK, NOTICE, language_field, unreviewed};
use serde_json::json;

/// The dialog has the shared field with this plugin's languages: each choice has the mark while its
/// own language is unreviewed. What a mixed set shows is in crates/plugin-panel/tests/notice.rs.
#[test]
fn each_unreviewed_language_of_the_settings_has_the_mark() {
    let schema = rate_schema().expect("schema");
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

/// The saved report says it too: the sentence stands for an unreviewed language that the check
/// speaks and not for English, the language the texts were written in.
#[test]
fn the_report_says_it_in_the_language_of_the_check() {
    for tag in ["de", "fr", "en"] {
        let says = report("deep_hole", tag).contains(NOTICE);
        assert_eq!(says, unreviewed(tag, REVIEWED), "{tag}");
    }
}

/// The page of `name` as the plugin makes it in `language`: the run that rates speaks the
/// language, and the page of the run is made inside the run (component.rs), as the saved report
/// above is.
fn make_it_page(name: &str, language: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    with_language(language, || {
        let rated = rate(&text, &Settings::default(), &["Body1".into()], &[]).expect("rate");
        let (answers, _) = make_it::answers(&json!({})).expect("answers");
        let sheet = make_it::sheet_of(&rated.brep, name, &rated.settings, &answers).expect("sheet");
        make_it::html(&sheet)
    })
}

/// The Make it page says it too (CamCraftLabs#1690): the sentence stands for an unreviewed
/// language that the page is made in, and not for English, the language the texts were written
/// in, nor for a language the catalogs say was reviewed.
#[test]
fn the_make_it_page_says_it() {
    for tag in ["de", "fr", "en"] {
        let page = make_it_page("deep_hole", tag);
        let says = page.contains(NOTICE);
        assert_eq!(says, unreviewed(tag, REVIEWED), "{tag}");
        assert_eq!(page.contains("class=\"notice\""), says, "{tag}");
    }
}
