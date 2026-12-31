//! The notice of a machine translation (CamCraftLabs#1633): the one sentence says what the user
//! meets, and it stands for a language only while no native speaker has reviewed it.
//! Provenance: our own tests.

use plugin_panel::notice::{NOTICE, field_notice, report_notice, unreviewed};

/// The sentence names the four things the issue of CamCraftLabs#1633 asks for.
#[test]
fn the_sentence_says_what_it_must() {
    for word in [
        "Machine translation",
        "not reviewed by a native speaker",
        "Mistakes are possible",
        "the English one counts",
    ] {
        assert!(NOTICE.contains(word), "{word} in {NOTICE}");
    }
    assert!(!NOTICE.contains('\n'), "one short sentence");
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

/// The Settings offer every language beside English: the sentence stands while any of them has no
/// native speaker's review, and goes when every one of them was reviewed.
#[test]
fn the_field_notice_goes_when_every_offered_language_was_reviewed() {
    let offered = ["de", "fr"];
    assert_eq!(field_notice(&offered, &[]), Some(NOTICE));
    // One reviewed language leaves the sentence for the others.
    assert_eq!(field_notice(&offered, &["fr"]), Some(NOTICE));
    assert_eq!(field_notice(&offered, &["de", "fr"]), None);
    assert_eq!(field_notice(&[], &[]), None);
}

/// A report speaks one language: the sentence stands for it while no native speaker reviewed it.
#[test]
fn the_report_notice_goes_for_english_and_for_a_reviewed_language() {
    assert_eq!(report_notice("de", &[]), Some(NOTICE));
    assert_eq!(report_notice("en", &[]), None);
    assert_eq!(report_notice("de", &["de"]), None);
    assert_eq!(report_notice("fr", &["de"]), Some(NOTICE));
}
