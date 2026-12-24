//! The text catalog (CamCraftLabs#711, #1107): no user-visible text is written in the code, every
//! id in the code is in the catalog and every text of the catalog is used.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;

use code_text::{literals, reads_as_text, sources};
use moldability_plugin::text::{self, language, t, tf, tn};
use std::collections::BTreeSet;
use std::path::Path;

/// Literals that read as words and that no user of the panel sees as a text to translate.
const NOT_SHOWN: [(&str, &str); 6] = [
    (
        "Moldability",
        "the plugin's name, the same in every language",
    ),
    ("Inspect", "SolidCraft's own name of its ribbon tab"),
    (
        "entry `{name}` has no name",
        "only while the plugin is packaged",
    ),
    ("moldability: check failed: {} {}", "SolidCraft's log"),
    (
        "moldability: model.faces of {b} failed ({e:?}); its faces are numbered, not named",
        "SolidCraft's log",
    ),
    ("moldability: {text}", "SolidCraft's log"),
];

/// Every literal of the plugin's code as (file:line, literal).
fn code() -> Vec<(String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for path in sources(&src) {
        let text = std::fs::read_to_string(&path).expect("source");
        let name = path.strip_prefix(&src).expect("in src").display();
        for (line, literal) in literals(&text) {
            out.push((format!("{name}:{line}"), literal));
        }
    }
    assert!(out.len() > 300, "only {} literals found", out.len());
    out
}

#[test]
fn no_user_visible_text_is_written_in_the_code() {
    let code = code();
    let wrong: Vec<String> = code
        .iter()
        .filter(|(_, s)| reads_as_text(s) && !NOT_SHOWN.iter().any(|(known, _)| known == s))
        .map(|(at, s)| format!("{at}: \"{s}\""))
        .collect();
    assert!(
        wrong.is_empty(),
        "move these texts to locales/en.json:\n{}",
        wrong.join("\n")
    );
    for (known, _) in NOT_SHOWN {
        assert!(code.iter().any(|(_, s)| s == known), "not used: {known}");
    }
}

#[test]
fn every_id_in_the_code_has_a_text_and_every_text_is_used() {
    let ids: BTreeSet<&str> = text::catalog("en").keys().copied().collect();
    let group = |id: &str| id.split('.').next().unwrap_or_default().to_string();
    let groups: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
    let code = code();
    let used: BTreeSet<&str> = code.iter().map(|(_, s)| s.as_str()).collect();
    for (at, s) in &code {
        let shaped = s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || ".-_".contains(c));
        if shaped && groups.contains(&group(s)) {
            assert!(ids.contains(s.as_str()), "{at}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

/// Every catalog is an object of non-empty texts under ids of the catalog's shape; the ids are
/// the same in every catalog but the translations' [`text::NOTE`].
#[test]
fn the_catalogs_are_well_formed() {
    for (lang, json) in text::CATALOGS {
        let catalog = text::catalog(lang);
        assert!(json.starts_with('{'), "{lang}.json is not an object");
        for (id, text) in catalog {
            assert!(!text.trim().is_empty(), "{lang}.json: {id} has no text");
            assert!(
                *id == text::NOTE
                    || id
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || ".-_".contains(c)),
                "{lang}.json: `{id}` is no id"
            );
        }
    }
}

#[test]
fn texts_are_english_until_solidcraft_gives_a_language() {
    assert_eq!(language(), "en");
    assert_eq!(t("button.check"), "Check again");
    assert_eq!(text::text_in("xx", "button.check"), "Check again");
    let forms = ("summary.hints.one", "summary.hints.other");
    assert_eq!(tn(forms, 1, &[]), "1 hint, advice only: see Hints.");
    assert_eq!(tn(forms, 3, &[]), "3 hints, advice only: see Hints.");
    assert_eq!(tf("finding.where", &[("place", &"{n}")]), "Where: {n}");
}

/// build.rs turns each JSON file into the table `text::catalog` serves: the same ids and the
/// same texts, sorted by id (CamCraftLabs#1107; the listener runs on half a fixed fuel, #566, so
/// the tables are made at compile time and no JSON is parsed while the plugin runs).
#[test]
fn the_served_table_is_the_json_file() {
    for (lang, json) in text::CATALOGS {
        let value: serde_json::Value = serde_json::from_str(json).expect("the catalog is JSON");
        let object = value.as_object().expect("the catalog is an object");
        let mut from_file: Vec<(&str, &str)> = object
            .iter()
            .map(|(id, text)| (id.as_str(), text.as_str().expect("a text")))
            .collect();
        from_file.sort_unstable_by_key(|(id, _)| *id);
        let served: Vec<(&str, &str)> = text::catalog(lang)
            .into_iter()
            .map(|&(id, text)| (id, text))
            .collect();
        assert_eq!(from_file, served, "{lang}.json and its table differ");
    }
}

#[test]
fn the_scan_finds_text_in_code() {
    let source = r##"
        // "A comment is not text"
        /* "Nor is this" */
        fn f<'a>(x: &'a str) -> char {
            say("Press \"Check\" again");
            let c = '"';
            json!({"title": "Settings", "type": "string"});
            say(r#"a raw "text" here"#);
            format!("{n} {a}.{b}");
            run("model.faces");
        }"##;
    let found: Vec<(usize, String)> = literals(source)
        .into_iter()
        .filter(|(_, s)| reads_as_text(s))
        .collect();
    let want = [
        (5, r#"Press \"Check\" again"#),
        (7, "Settings"),
        (8, r#"a raw "text" here"#),
    ];
    assert_eq!(found, want.map(|(n, s)| (n, s.to_string())));
}
