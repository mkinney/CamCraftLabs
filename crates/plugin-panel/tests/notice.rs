//! The notice of a machine translation (CamCraftLabs#1633): the texts say what the user meets, and
//! they stand for a language only while no native speaker has reviewed it.
//! Provenance: our own tests.

use plugin_panel::notice::{MARK, MARK_HELP, NOTICE, language_field, report_notice, unreviewed};
use serde_json::{Value, json};

/// The sentence names the four things that CamCraftLabs#1633 asks for, and so do the mark and its
/// help together.
#[test]
fn the_texts_say_what_they_must() {
    for word in [
        "Machine translation",
        "not reviewed by a native speaker",
        "Mistakes are possible",
        "the English one counts",
    ] {
        assert!(NOTICE.contains(word), "{word} in {NOTICE}");
        assert!(
            MARK_HELP.to_lowercase().contains(&word.to_lowercase()),
            "{word} in {MARK_HELP}"
        );
    }
    assert!(!NOTICE.contains('\n'), "one short sentence");
    // The help names the mark as the list shows it, and speaks of the marked languages only.
    let start = format!("A language marked \"{MARK}\" ");
    assert!(MARK_HELP.starts_with(&start), "{MARK_HELP}");
}

#[test]
fn a_language_is_unreviewed_unless_its_catalogs_say_otherwise() {
    assert!(unreviewed("de", &[]));
    assert!(unreviewed("zh-cn", &[]));
    // English is the source, never a translation of itself.
    assert!(!unreviewed("en", &[]));
    assert!(!unreviewed("EN", &[]));
    // The tags are compared without case, as the catalogs keep them.
    assert!(!unreviewed("de", &["DE"]));
    assert!(unreviewed("de", &["fr"]));
}

const OFFERED: [(&str, &str); 3] = [("de", "Deutsch"), ("fr", "Français"), ("zh-CN", "简体中文")];

/// What the closed Language field shows when `tag` is chosen.
fn shown(field: &Value, tag: &str) -> String {
    let choices = field["oneOf"].as_array().expect("choices");
    let choice = choices.iter().find(|c| c["const"] == tag).expect(tag);
    choice["title"].as_str().expect("title").to_string()
}

/// Some languages reviewed and some not (the review of the pull request): each choice says what is
/// true of its own language.
#[test]
fn a_mixed_set_marks_only_the_unreviewed_languages() {
    let field = language_field(&OFFERED, &["de", "zh-cn"]);
    assert_eq!(shown(&field, "en"), "English");
    assert_eq!(shown(&field, "de"), "Deutsch");
    assert_eq!(shown(&field, "fr"), format!("Français - {MARK}"));
    assert_eq!(shown(&field, "zh-CN"), "简体中文");
    assert_eq!(field["description"], json!(MARK_HELP));
}

#[test]
fn english_has_no_mark_when_no_language_was_reviewed() {
    let field = language_field(&OFFERED, &[]);
    assert_eq!(field["default"], "en");
    assert_eq!(shown(&field, "en"), "English");
    for (tag, name) in OFFERED {
        assert_eq!(shown(&field, tag), format!("{name} - {MARK}"));
    }
}

#[test]
fn nothing_is_left_when_every_language_was_reviewed() {
    let field = language_field(&OFFERED, &["de", "fr", "zh-cn"]);
    for (tag, name) in OFFERED {
        assert_eq!(shown(&field, tag), name);
    }
    assert!(field.get("description").is_none(), "{field}");
}

/// A report speaks one language: the sentence stands for it while no native speaker reviewed it.
#[test]
fn the_report_notice_goes_for_english_and_for_a_reviewed_language() {
    assert_eq!(report_notice("de", &[]), Some(NOTICE));
    assert_eq!(report_notice("en", &[]), None);
    assert_eq!(report_notice("de", &["de"]), None);
    assert_eq!(report_notice("fr", &["de"]), Some(NOTICE));
}
