use super::*;
use serde::Deserialize;

const EN: crate::catalog::Entries = &[("x.only", "Only English")];
const DE: crate::catalog::Entries = &[
    ("t.R1.suggestions.1.fix", "Zweite Abhilfe"),
    ("t.R1.title", "Titel"),
];
const TEXTS: DataTexts = DataTexts {
    catalogs: Catalogs {
        english: EN,
        others: &[("de", DE)],
    },
    prefix: "t",
    shown: &["title", "fix", "text", "note"],
    not_shown: &["source", "note"],
};
const FILE: &str = r#"{"title": "A title", "source": "A Book, p. 3",
    "suggestions": [{"fix": "First fix"}, {"fix": "Second fix"}],
    "values": {"melt": {"text": "under"}, "pour": {"text": "One pour", "note": "Ab cd"}},
    "note": "For maintainers", "id": "aluminum-6061"}"#;

#[derive(Debug, Deserialize, PartialEq)]
struct Fix {
    fix: String,
}
#[derive(Debug, Deserialize, PartialEq)]
struct Rule {
    title: String,
    source: String,
    suggestions: Vec<Fix>,
    values: serde_json::Value,
    id: String,
}

#[test]
fn ids_are_where_the_text_is_in_the_file() {
    let en = TEXTS.english("R1", FILE).expect("json");
    let ids: Vec<&str> = en.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "t.R1.suggestions.0.fix",
            "t.R1.suggestions.1.fix",
            "t.R1.title",
            "t.R1.values.pour.note",
            "t.R1.values.pour.text"
        ]
    );
    assert_eq!(en[0].1, "First fix");
}

#[test]
fn a_language_replaces_what_it_has_and_keeps_english_for_the_rest() {
    let de: Rule = TEXTS.parse("de-AT", "R1", FILE).expect("de");
    assert_eq!(de.title, "Titel");
    assert_eq!(de.suggestions[0].fix, "First fix");
    assert_eq!(de.suggestions[1].fix, "Zweite Abhilfe");
    assert_eq!(de.source, "A Book, p. 3");
    assert_eq!(de.values["melt"]["text"], "under");
    let en: Rule = TEXTS.parse("en", "R1", FILE).expect("en");
    let unknown: Rule = TEXTS.parse("xx", "R1", FILE).expect("xx");
    assert_eq!(en, serde_json::from_str::<Rule>(FILE).expect("plain"));
    assert_eq!(unknown, en);
    assert_eq!(TEXTS.catalogs.own("de", "t.R1.title"), Some("Titel"));
    assert_eq!(TEXTS.catalogs.own("en", "x.only"), None);
}

#[test]
fn a_text_field_that_nobody_classified_is_found() {
    assert_eq!(
        TEXTS.unclassified(FILE).expect("json"),
        Vec::<String>::new()
    );
    let more = r#"{"title": "T", "why": "Chips weld", "why2": ["ab cd", "ef gh"], "id": "x-y"}"#;
    assert_eq!(
        TEXTS.unclassified(more).expect("json"),
        ["why: \"Chips weld\"", "why2: \"ab cd\""]
    );
}

#[test]
fn a_translated_data_text_is_checked_against_its_english() {
    let data = TEXTS.english("R1", FILE).expect("json");
    assert!(TEXTS.catalogs.problems_with(&data).is_empty());
    let problems = TEXTS.catalogs.problems();
    assert_eq!(problems.len(), 2, "{problems:?}");
}
