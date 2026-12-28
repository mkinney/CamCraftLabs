//! Which language a run speaks (CamCraftLabs#1504). A rating speaks the language that the Settings
//! chose, and the rating that saves a language speaks that one already. Every other run works on the
//! panel that is there, so it speaks the language that the panel was made in, until the next rating:
//! texts of two languages never stand in one panel, and nothing kept is compared with a text of
//! another language. `component/language.rs` reads and writes the keys. Provenance: our own code.

use crate::options::settings_to_save;
use crate::text::{LANGUAGES, language};
use serde_json::{Value, json};

/// The user storage key of the language that the Settings chose: the tag as one small JSON string,
/// so that the `design.changed` listener reads it on its fixed fuel.
pub const KEY: &str = "language";
/// The user storage key of the language that the panel on the screen was drawn in, in the same form.
pub const DRAWN: &str = "language_drawn";

/// The entries that start with a new rating and draw nothing of an old one.
const RATINGS: [&str; 3] = ["rate", "report-save", crate::make_it::ENTRY];

/// The language that the dialog `values` give, English for one that the Settings do not offer; none
/// when they give none.
pub fn language_of(values: &Value) -> Option<&'static str> {
    let given = values.get("language")?.as_str()?;
    let known = LANGUAGES.iter().find(|(tag, _)| *tag == given);
    Some(known.map_or("en", |(tag, _)| *tag))
}

/// The language of the run `entry` with `params`: `chosen` is the saved one, and `panel` that of the
/// panel, if there is one. A language that a rating is about to save is read from its parameters, so a
/// rating that is refused for its settings saves neither them nor their language.
pub fn of_run(
    entry: &str,
    params: &str,
    chosen: impl FnOnce() -> String,
    panel: impl FnOnce() -> Option<String>,
) -> String {
    if !RATINGS.contains(&entry) {
        return panel().unwrap_or_else(chosen);
    }
    let params = serde_json::from_str(params).unwrap_or(Value::Null);
    let saves = settings_to_save(&params);
    let given = saves.as_ref().and_then(language_of);
    given.map_or_else(chosen, String::from)
}

/// The settings to save with their language: a call that gives other settings and no language keeps
/// the one that the user chose, which such a run speaks.
pub fn with_tag(mut values: Value) -> Value {
    if language_of(&values).is_none() && language() != "en" {
        values["language"] = json!(language());
    }
    values
}

/// The language of a panel that an older version kept: it had no other.
pub fn english() -> String {
    "en".into()
}
