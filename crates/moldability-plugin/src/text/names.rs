//! The choices of the Settings' Language field (CamCraftLabs#1504). A language is named by its
//! own name, the same in every language, so this is no text to translate; the code-text scan of
//! tests/text.rs leaves this folder alone. The languages themselves are [`crate::text::LANGUAGES`],
//! made from `locales/` by build.rs. Provenance: our own code.

use crate::text::{LANGUAGES, REVIEWED};
use serde_json::Value;

/// The Language field without its title: English and each language of [`LANGUAGES`], each by its
/// own name, which no translation changes (CamCraftLabs#1504), with a mark while no native speaker
/// has reviewed it (CamCraftLabs#1633).
pub fn language_field() -> Value {
    plugin_panel::notice::language_field(LANGUAGES, REVIEWED)
}
