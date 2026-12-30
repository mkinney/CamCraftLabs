use super::*;
use crate::catalog::Texts;
use serde::Deserialize;

const EN: crate::catalog::Entries = &[("x.only", "Only English")];
const TEXTS: DataTexts = DataTexts {
    catalogs: Catalogs {
        english: EN,
        others: &[],
    },
    prefix: "t",
    shown: &["title", "fix", "trade_off", "text", "note", "name"],
    not_shown: &["source", "note", "id"],
    matched: &["under"],
};
const FILE: &str = r#"{"title": "A title", "source": "A Book, p. 3",
    "suggestions": [{"fix": "First fix", "trade_off": "First cost"}, {"fix": "Second fix"}],
    "values": {"melt": {"text": "under"}, "pour": {"text": "One pour", "note": "Ab cd"},
        "power": {"text": "400 W"}, "clamp": {"text": "vise"}},
    "processes": [{"name": "honing"}, {"name": "lapping", "id": "lap"}],
    "note": "For maintainers", "id": "aluminum-6061"}"#;

#[derive(Debug, Deserialize, PartialEq)]
struct Fix {
    fix: String,
    trade_off: Option<String>,
}
#[derive(Debug, Deserialize, PartialEq)]
struct Rule {
    title: String,
    source: String,
    suggestions: Vec<Fix>,
    values: serde_json::Value,
    processes: serde_json::Value,
    id: String,
}

/// The key of the item `at` of the list `list` in `json`.
fn key(json: &str, list: &str, at: usize, field: &str) -> String {
    let v: Value = serde_json::from_str(json).expect("json");
    TEXTS.item_key(&v[list][at], field)
}

/// [`TEXTS`] with a German catalog of `entries`.
fn german(entries: crate::catalog::Entries) -> DataTexts {
    let others: &'static [(&'static str, Texts)] =
        Box::leak(vec![("de", Texts::Plain(entries))].into_boxed_slice());
    DataTexts {
        catalogs: Catalogs {
            english: EN,
            others,
        },
        ..TEXTS
    }
}

fn leak(pairs: Vec<(String, &'static str)>) -> crate::catalog::Entries {
    let mut out: Vec<(&'static str, &'static str)> = pairs
        .into_iter()
        .map(|(id, text)| (&*Box::leak(id.into_boxed_str()), text))
        .collect();
    out.sort();
    Box::leak(out.into_boxed_slice())
}

#[test]
fn ids_are_where_the_text_is_in_the_file() {
    let en = TEXTS.english("R1", FILE).expect("json");
    // The order of the keys of the file under serde_json's `preserve_order` feature (the plugin
    // crates ask for it, CamCraftLabs#1505) and the alphabetical order without it: the test reads
    // the ids as a set, and each id still names its place in the file.
    let mut ids: Vec<&str> = en.iter().map(|(id, _)| id.as_str()).collect();
    ids.sort();
    let (first, second) = (
        key(FILE, "suggestions", 0, "suggestions"),
        key(FILE, "suggestions", 1, "suggestions"),
    );
    let honing = key(FILE, "processes", 0, "processes");
    let mut want = [
        format!("t.R1.processes.{honing}.name"),
        "t.R1.processes.lap.name".to_string(),
        format!("t.R1.suggestions.{first}.fix"),
        format!("t.R1.suggestions.{first}.trade_off"),
        format!("t.R1.suggestions.{second}.fix"),
        "t.R1.title".to_string(),
        "t.R1.values.clamp.text".to_string(),
        "t.R1.values.pour.note".to_string(),
        "t.R1.values.pour.text".to_string(),
    ];
    want.sort();
    assert_eq!(ids, want);
    let honing_id = format!("t.R1.processes.{honing}.name");
    assert_eq!(
        en.iter()
            .find(|(id, _)| id == &honing_id)
            .map(|(_, t)| t.as_str()),
        Some("honing")
    );
    assert_eq!(first.len(), 8);
    assert_ne!(first, second);
}

/// One word is a text too (`honing`, `vise`); a word that the code matches (`under`) and a value
/// with no word (`400 W`) keep no id.
#[test]
fn a_shown_word_has_an_id_and_a_matched_one_does_not() {
    let en = TEXTS.english("R1", FILE).expect("json");
    let texts: Vec<&str> = en.iter().map(|(_, t)| t.as_str()).collect();
    for want in ["honing", "lapping", "vise"] {
        assert!(texts.contains(&want), "{want}: {texts:?}");
    }
    for not in ["under", "400 W"] {
        assert!(!texts.contains(&not), "{not}: {texts:?}");
    }
}

#[test]
fn a_language_replaces_what_it_has_and_keeps_english_for_the_rest() {
    let second = key(FILE, "suggestions", 1, "suggestions");
    let texts = german(leak(vec![
        (format!("t.R1.suggestions.{second}.fix"), "Zweite Abhilfe"),
        ("t.R1.title".to_string(), "Titel"),
    ]));
    let de: Rule = texts.parse("de-AT", "R1", FILE).expect("de");
    assert_eq!(de.title, "Titel");
    assert_eq!(de.suggestions[0].fix, "First fix");
    assert_eq!(de.suggestions[1].fix, "Zweite Abhilfe");
    assert_eq!(de.source, "A Book, p. 3");
    assert_eq!(de.values["melt"]["text"], "under");
    let en: Rule = texts.parse("en", "R1", FILE).expect("en");
    let unknown: Rule = texts.parse("xx", "R1", FILE).expect("xx");
    assert_eq!(en, serde_json::from_str::<Rule>(FILE).expect("plain"));
    assert_eq!(unknown, en);
    assert_eq!(texts.catalogs.own("de", "t.R1.title"), Some("Titel"));
    assert_eq!(texts.catalogs.own("en", "x.only"), None);
}

/// Swapping two items of a list keeps each translation with its own item, and an item whose
/// English changed keeps no old translation.
#[test]
fn a_list_in_another_order_keeps_each_translation_with_its_item() {
    let first = key(FILE, "suggestions", 0, "suggestions");
    let texts = german(leak(vec![(
        format!("t.R1.suggestions.{first}.fix"),
        "Erste Abhilfe",
    )]));
    let swapped = FILE.replace(
        r#"[{"fix": "First fix", "trade_off": "First cost"}, {"fix": "Second fix"}]"#,
        r#"[{"fix": "Second fix"}, {"fix": "First fix", "trade_off": "First cost"}]"#,
    );
    assert_ne!(swapped, FILE);
    let de: Rule = texts.parse("de", "R1", &swapped).expect("de");
    assert_eq!(de.suggestions[0].fix, "Second fix");
    assert_eq!(de.suggestions[1].fix, "Erste Abhilfe");
    assert_eq!(de.suggestions[1].trade_off.as_deref(), Some("First cost"));
    let edited = FILE.replace("First cost", "Another cost");
    let de: Rule = texts.parse("de", "R1", &edited).expect("de");
    assert_eq!(de.suggestions[0].fix, "First fix");
    let data = texts.english("R1", &edited).expect("json");
    assert_eq!(texts.catalogs.problems_with(&data).len(), 1);
}

#[test]
fn a_text_field_that_nobody_classified_is_found() {
    assert_eq!(
        TEXTS.unclassified(FILE).expect("json"),
        Vec::<String>::new()
    );
    let more = r#"{"title": "T", "why": "Chips weld", "why2": ["ab cd", "ef gh"],
        "how": "honing", "id": "x-y", "group": "P"}"#;
    // The order of the keys of the file under serde_json's `preserve_order` feature (the plugin
    // crates ask for it, CamCraftLabs#1505) and the alphabetical order without it.
    let mut found = TEXTS.unclassified(more).expect("json");
    found.sort();
    let mut want = ["how: \"honing\"", "why: \"Chips weld\"", "why2: \"ab cd\""];
    want.sort();
    assert_eq!(found, want);
}

#[test]
fn a_translated_data_text_is_checked_against_its_english() {
    let texts = german(leak(vec![
        ("t.R1.title".to_string(), "Titel"),
        ("t.R1.values.clamp.text".to_string(), "Schraubstock"),
    ]));
    let data = texts.english("R1", FILE).expect("json");
    assert!(texts.catalogs.problems_with(&data).is_empty());
    let problems = texts.catalogs.problems();
    assert_eq!(problems.len(), 2, "{problems:?}");
}
