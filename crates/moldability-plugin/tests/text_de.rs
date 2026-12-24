//! German catalog coverage and fallback checks (CamCraftLabs#711). tests/translations.rs checks the
//! texts of every language (CamCraftLabs#1107). Provenance: our own tests of the public catalog
//! interface.

use moldability_plugin::text::{CATALOGS, language, t};

#[test]
fn german_covers_every_text() {
    let german = CATALOGS
        .others
        .iter()
        .find(|(tag, _)| *tag == "de")
        .unwrap()
        .1;
    assert_eq!(
        german.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        CATALOGS
            .english
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>()
    );
    assert!(german.iter().all(|(_, value)| !value.trim().is_empty()));
    assert!(CATALOGS.problems().is_empty());
}

#[test]
fn regional_tags_use_german_and_missing_text_uses_english() {
    for tag in ["de", "DE", "de-CH", "de_AT"] {
        assert_eq!(CATALOGS.text(tag, "button.check"), "Neu prüfen");
        assert_ne!(
            CATALOGS.text(tag, "error.no_body"),
            CATALOGS.text("en", "error.no_body")
        );
    }
    assert_eq!(CATALOGS.text("xx", "button.check"), "Check again");
    assert_eq!(
        CATALOGS.text("xx", "error.no_body"),
        CATALOGS.text("en", "error.no_body")
    );
    assert_eq!(language(), "en");
    assert_eq!(t("button.check"), "Check again");
}
