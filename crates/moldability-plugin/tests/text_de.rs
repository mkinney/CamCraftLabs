//! German catalog coverage and fallback checks (CamCraftLabs#711).
//! Provenance: our own tests of the public catalog interface.

use moldability_plugin::text::{CATALOGS, language, t};

#[test]
fn german_covers_the_controls_and_result_panel() {
    let german = CATALOGS
        .others
        .iter()
        .find(|(tag, _)| *tag == "de")
        .unwrap()
        .1;
    let expected: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, _)| {
            [
                "button.",
                "choice.",
                "finding.",
                "hint.",
                "panel.",
                "progress.",
                "section.",
                "severity.",
                "status.",
                "summary.",
            ]
            .iter()
            .any(|p| id.starts_with(p))
        })
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(
        german.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        expected
    );
    assert!(german.iter().all(|(_, value)| !value.trim().is_empty()));
    assert!(CATALOGS.problems().is_empty());
}

#[test]
fn regional_tags_use_german_and_missing_text_uses_english() {
    for tag in ["de", "DE", "de-CH", "de_AT"] {
        assert_eq!(CATALOGS.text(tag, "button.check"), "Neu prüfen");
        assert_eq!(
            CATALOGS.text(tag, "error.no_body"),
            CATALOGS.text("en", "error.no_body")
        );
    }
    assert_eq!(CATALOGS.text("xx", "button.check"), "Check again");
    assert_eq!(language(), "en");
    assert_eq!(t("button.check"), "Check again");
}
