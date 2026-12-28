//! The choices of the Settings' Language field (CamCraftLabs#1504). A language is named by its
//! own name, the same in every language, so this is no text to translate; the code-text scan of
//! tests/text.rs leaves this folder alone. The languages themselves are [`crate::text::LANGUAGES`],
//! made from `locales/` by build.rs. Provenance: our own code.

use crate::text::LANGUAGES;
use serde_json::{Value, json};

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
