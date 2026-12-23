//! The translated catalogs of the plugin (locales/, CamCraftLabs#1106): each has every English
//! text with its numbers, units, placeholders and typed words, and fits where it is shown.
//! tests/text_de.rs holds German to more. Provenance: our own tests.

#[path = "../../findings/tests/translation_check/mod.rs"]
mod translation_check;

use machinability_plugin::panel::{STATUS_ROWS, WIDTH, rows_of};
use machinability_plugin::text::{CATALOGS, language, t};
use plugin_panel::text::placeholders;
use std::path::Path;
use translation_check::{catalog_errors, file_errors};

#[test]
fn each_language_has_every_text_with_its_numbers_and_typed_words() {
    let found = catalog_errors(&CATALOGS, &[]);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn the_plugin_and_its_findings_have_the_same_languages() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let (tags, found) = file_errors(&dir);
    assert!(found.is_empty(), "{}", found.join("\n"));
    let of_findings: Vec<&str> = machinability::text::CATALOGS
        .others
        .iter()
        .map(|(tag, _)| *tag)
        .collect();
    assert_eq!(
        tags.iter().map(String::as_str).collect::<Vec<_>>(),
        of_findings
    );
    assert_eq!(language(), "en");
    machinability::text::with_language("de", || {
        assert_eq!((language(), t("button.rate")), ("de", "Neu bewerten"));
    });
}

/// `text` with every placeholder replaced by a short value.
fn filled(text: &str) -> String {
    placeholders(text).iter().fold(text.to_string(), |t, name| {
        t.replace(&format!("{{{name}}}"), "x")
    })
}

/// The limits that tests/install_dialog.rs and tests/manifest.rs hold the English texts to.
#[test]
fn each_text_fits_where_it_is_shown() {
    for (tag, entries) in CATALOGS.others {
        for (id, text) in *entries {
            let (at, bytes, chars) = (format!("{tag}: {id}"), text.len(), text.chars().count());
            if id.starts_with("entry.") && id.ends_with(".title") {
                assert!(bytes <= 80, "{at}: {bytes} bytes");
            }
            if id.starts_with("entry.") && id.ends_with(".text") {
                assert!(bytes <= 160, "{at}: {bytes} bytes");
            }
            if id.starts_with("ribbon.") {
                assert!(!text.contains('-') && bytes <= 80, "{at}: {text}");
            }
            if id.starts_with("button.") {
                assert!(chars <= WIDTH, "{at}: {chars} characters");
            }
            if *id == "plugin.description" {
                assert!(chars <= 240, "{at}: {chars} characters");
            }
            if id.starts_with("status.") {
                let most = rows_of(&filled(CATALOGS.text("en", id)), 20).len();
                let rows = rows_of(&filled(text), 20).len();
                assert!(rows <= most.max(STATUS_ROWS), "{at}: {rows} rows");
            }
        }
    }
}

/// A text that tells the user to press a button or run a command names it as it is shown.
#[test]
fn a_text_names_a_button_by_its_label() {
    let is_label = |id: &str| {
        id.starts_with("button.")
            || id.starts_with("ribbon.")
            || (id.starts_with("entry.") && id.ends_with(".title"))
    };
    // One word (`Rate`, `Intent`) is mostly a word of the sentence.
    let mut labels: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, en)| is_label(id) && (en.contains(' ') || *en == "Settings"))
        .collect();
    labels.sort_by_key(|(_, en)| std::cmp::Reverse(en.len()));
    for (tag, _) in CATALOGS.others {
        let mut seen = 0;
        for (id, en) in CATALOGS.english.iter().filter(|(id, _)| !is_label(id)) {
            let text = CATALOGS.text(tag, id).to_lowercase();
            let mut rest = en.to_string();
            for (label, name) in &labels {
                if rest.contains(name) {
                    rest = rest.replace(name, " ");
                    seen += 1;
                    let own = CATALOGS.text(tag, label);
                    assert!(
                        text.contains(&own.to_lowercase()),
                        "{tag}: {id} does not say {own}: {text}"
                    );
                }
            }
        }
        assert!(seen > 20, "{tag}: only {seen} names");
    }
}
