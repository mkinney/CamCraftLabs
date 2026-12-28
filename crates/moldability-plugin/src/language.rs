//! Which language a run speaks (CamCraftLabs#1504). A check speaks the language that the Settings
//! chose, and the check that saves a language speaks that one already. Every other run works on the
//! panel that is there, so it speaks the language that the panel was made in, until the next check:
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

/// The entries that make a new check and draw nothing of an old one.
const CHECKS: [&str; 3] = ["check", "export-report", "check-part"];

/// The tag of [`LANGUAGES`] for `given` in any case, English for one that the Settings do not offer:
/// [`language`] gives `zh-cn` where the Settings have `zh-CN` (CamCraftLabs#1538).
fn offered(given: &str) -> &'static str {
    let mut known = LANGUAGES.iter().map(|(tag, _)| *tag);
    known
        .find(|tag| tag.eq_ignore_ascii_case(given))
        .unwrap_or("en")
}

/// The language that the dialog `values` give, English for one that the Settings do not offer; none
/// when they give none.
pub fn language_of(values: &Value) -> Option<&'static str> {
    Some(offered(values.get("language")?.as_str()?))
}

/// The language of the run `entry` with `params`: `chosen` is the saved one, and `panel` that of the
/// panel, if there is one. A language that a check is about to save is read from its parameters, so a
/// check that is refused for its settings saves neither them nor their language.
pub fn of_run(
    entry: &str,
    params: &str,
    chosen: impl FnOnce() -> String,
    panel: impl FnOnce() -> Option<String>,
) -> String {
    if !CHECKS.contains(&entry) {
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
        values["language"] = json!(offered(language()));
    }
    values
}

/// Whether a check with the values `a` finds the same as one with `b`: the language changes only the
/// words.
pub fn same_check(a: &Value, b: &Value) -> bool {
    let rest = |v: &Value| {
        let mut v = v.clone();
        if let Some(fields) = v.as_object_mut() {
            fields.remove("language");
        }
        v
    };
    rest(a) == rest(b)
}

/// The language of a panel that an older version kept: it had no other.
pub fn english() -> String {
    "en".into()
}
