//! The text catalogs (CamCraftLabs#711): the English fallback, the placeholders and the checks
//! of a catalog. The German words are stand-ins for these tests; no plugin has them.
//! Provenance: our own tests.

use plugin_panel::text::{Catalogs, Texts, fill, is_filled, placeholders};

const CATALOGS: Catalogs = Catalogs {
    english: &[
        ("a.count", "{n} findings in {part}"),
        ("a.title", "Results"),
        ("b.only", "Only in English"),
    ],
    others: &[
        (
            "de",
            Texts::Plain(&[
                ("a.count", "In {part}: {n} Befunde"),
                ("a.title", "Ergebnisse"),
                ("b.only", ""),
            ]),
        ),
        ("de-at", Texts::Plain(&[("a.title", "Ergebnis")])),
    ],
};

#[test]
fn a_language_gives_its_own_text() {
    assert_eq!(CATALOGS.text("en", "a.title"), "Results");
    assert_eq!(CATALOGS.text("de", "a.title"), "Ergebnisse");
    assert_eq!(CATALOGS.text("de-at", "a.title"), "Ergebnis");
    for tag in ["de-CH", "de_CH", "DE", " de "] {
        assert_eq!(CATALOGS.text(tag, "a.title"), "Ergebnisse", "{tag}");
    }
    assert_eq!(CATALOGS.text("de_AT", "a.title"), "Ergebnis");
}

#[test]
fn an_unknown_language_or_a_missing_text_is_english() {
    for tag in ["fr", "", "x-y-z", "en-GB", "d"] {
        assert_eq!(CATALOGS.text(tag, "a.title"), "Results", "{tag}");
    }
    // Empty in German, and not there at all in Austrian German.
    assert_eq!(CATALOGS.text("de", "b.only"), "Only in English");
    assert_eq!(CATALOGS.text("de-at", "b.only"), "Only in English");
    assert_eq!(CATALOGS.text("de", "no.such"), "no.such");
}

#[test]
fn placeholders_are_filled_by_name() {
    let args: [(&str, &dyn std::fmt::Display); 2] = [("n", &2), ("part", &"{n} lid")];
    let say = |tag| fill(CATALOGS.text(tag, "a.count"), &args);
    assert_eq!(say("en"), "2 findings in {n} lid");
    assert_eq!(say("de"), "In {n} lid: 2 Befunde");
    assert_eq!(fill("{x} and {n", &args), "{x} and {n");
    assert_eq!(placeholders("{b} {a} {b} {"), ["a", "b"]);
}

#[test]
fn a_filled_text_is_known_again() {
    let t = "the design has {n} triangles; use the tool";
    assert!(is_filled(t, &fill(t, &[("n", &7)])));
    assert!(!is_filled(t, "the design has no body"));
    assert!(is_filled("no body", "no body"));
    assert!(!is_filled("no body", "no body at all"));
}

#[test]
fn a_wrong_catalog_is_reported() {
    assert!(CATALOGS.problems().is_empty());
    let wrong = Catalogs {
        english: &[("b", "{n} b"), ("a", "a"), ("a", "")],
        others: &[("de", Texts::Plain(&[("b", "kein Platzhalter"), ("c", "c")]))],
    };
    let text = wrong.problems().join("\n");
    assert!(text.contains("en: `a` must come before `b`"), "{text}");
    assert!(text.contains("en: `a` must come before `a`"), "{text}");
    assert!(text.contains("en: `a` has no text"), "{text}");
    assert!(text.contains("de: `c` is not an English id"), "{text}");
    let sorted = Catalogs {
        english: &[("b", "{n} b")],
        others: wrong.others,
    };
    let text = sorted.problems().join("\n");
    assert!(
        text.contains("de: `b` must have the placeholders"),
        "{text}"
    );
}
