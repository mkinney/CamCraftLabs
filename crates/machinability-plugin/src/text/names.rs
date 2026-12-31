//! The languages of the Settings' Language field (CamCraftLabs#1504): the tags of `locales/`
//! with each language's own name, and the choices of the dialog field. A language is named by
//! its own name, the same in every language, so these are no texts to translate; the code-text
//! scan of tests/text.rs leaves the catalog folder alone. Provenance: our own code.

use serde_json::{Value, json};

/// The languages of the Settings' Language field besides English, as (tag, the language's own
/// name). The tags are those of `locales/` without [`NOT_IN_PANEL`]; tests/narrow.rs holds the list to the
/// folders and to the machinability crate's catalogs, so no language is offered without its texts.
pub const LANGUAGES: &[(&str, &str)] = &[
    ("bg", "Български"),
    ("cs", "Čeština"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fi", "Suomi"),
    ("fr", "Français"),
    ("hi", "हिन्दी"),
    ("hu", "Magyar"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("nl", "Nederlands"),
    ("no", "Norsk bokmål"),
    ("pl", "Polski"),
    ("pt", "Português (Brasil)"),
    ("ro", "Română"),
    ("ru", "Русский"),
    ("sv", "Svenska"),
    ("tr", "Türkçe"),
    ("uk", "Українська"),
    ("zh-cn", "简体中文"),
];

/// The catalogs that the Settings do not offer yet. SolidCraft 0.77.0 puts the words of its own
/// Arabic and Hebrew texts in the order of the screen, but not those of a plugin's panel, so an Arabic
/// sentence would stand there with its words from left to right (CamCraftLabs#1106). The web page
/// offers Arabic. When SolidCraft orders a panel's texts too, the tag moves to [`LANGUAGES`].
pub const NOT_IN_PANEL: &[&str] = &["ar"];

/// The choices of the Language field: English and each language of [`LANGUAGES`], each by its
/// own name, which no translation changes (CamCraftLabs#1504).
pub fn language_choices() -> Vec<Value> {
    let mut out = vec![json!({"const": "en", "title": "English"})];
    out.extend(
        LANGUAGES
            .iter()
            .map(|(tag, name)| json!({"const": tag, "title": name})),
    );
    out
}
