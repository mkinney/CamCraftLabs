//! The notice of a machine translation (CamCraftLabs#1633), in English like the web pages' notice of
//! their translations. A saved report has one language and says the whole sentence. The Settings
//! offer all languages in one field: SolidCraft draws the `description` of a field as one fixed
//! tooltip and nothing of the `description` of a choice, so the mark is in the name of each
//! unreviewed choice. Both go for a language when its catalogs say that a native speaker reviewed
//! them. Provenance: our own code, after the notices of the Moldability and Machinability web pages;
//! the dialog as SolidCraft documents it (docs/plugins.md, Apache-2.0).

use serde_json::{Value, json};

/// The sentence of a report: what its language is, that mistakes are possible in it, and what
/// counts when a text is unclear.
pub const NOTICE: &str = "Machine translation, not reviewed by a native speaker. Mistakes are possible; when a text is unclear, the English one counts.";

/// The mark in the name of an unreviewed language in the Settings.
pub const MARK: &str = "machine translation, not reviewed";

/// The tooltip of the Settings' field: what [`MARK`] means. It speaks only of the marked languages,
/// so it is right whichever language is chosen.
pub const MARK_HELP: &str = "A language marked \"machine translation, not reviewed\" was not reviewed by a native speaker. Mistakes are possible in it; when a text is unclear, the English one counts.";

/// True when `tag` is a language beside English whose catalogs do not say that a native speaker
/// reviewed it. The tags are compared without case, as the catalogs keep them.
pub fn unreviewed(tag: &str, reviewed: &[&str]) -> bool {
    !tag.eq_ignore_ascii_case("en") && !reviewed.iter().any(|r| r.eq_ignore_ascii_case(tag))
}

/// The **Language** field of the Settings without its title: English and each language of `offered`,
/// given as (tag, own name). Each unreviewed one has [`MARK`] in its name, so the field is right for
/// the language that is chosen; [`MARK_HELP`] goes when no language has the mark.
pub fn language_field(offered: &[(&str, &str)], reviewed: &[&str]) -> Value {
    let mut choices = vec![json!({"const": "en", "title": "English"})];
    let mut marked = false;
    for (tag, name) in offered {
        let title = if unreviewed(tag, reviewed) {
            marked = true;
            format!("{name} - {MARK}")
        } else {
            (*name).to_string()
        };
        choices.push(json!({"const": tag, "title": title}));
    }
    let mut field = json!({"type": "string", "default": "en", "oneOf": choices});
    if marked {
        field["description"] = json!(MARK_HELP);
    }
    field
}

/// The notice of a report made in `language`: the sentence when that language is unreviewed, none
/// for English and for a language whose catalogs say that it was reviewed.
pub fn report_notice(language: &str, reviewed: &[&str]) -> Option<&'static str> {
    unreviewed(language, reviewed).then_some(NOTICE)
}
