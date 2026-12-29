//! The text catalog (CamCraftLabs#711, #1107): no user-visible text is written in the code, every
//! id in the code is in the catalog and every text of the catalog is used.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;

use code_text::{literals, reads_as_text, sources};
use moldability_plugin::text::{CATALOGS, COUNTED, language, t, tf, tn};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Literals that read as words and that no user of the panel sees as a text to translate.
const NOT_SHOWN: [(&str, &str); 8] = [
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
    (
        "moldability: the step's faces are not selected ({e:?})",
        "SolidCraft's log",
    ),
    (
        "moldability: the view is not framed on the mold ({e:?})",
        "SolidCraft's log",
    ),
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
    let ids: BTreeSet<&str> = CATALOGS.english.iter().map(|(id, _)| *id).collect();
    // The derived ids of the counted pairs: `x.few` and `x.many` are only in the catalogs of the
    // languages whose counts need them (CamCraftLabs#1107).
    let derived: BTreeSet<&str> = COUNTED.iter().flat_map(|row| [row.1, row.2]).collect();
    let group = |id: &str| id.split('.').next().unwrap_or_default().to_string();
    let groups: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
    let code = code();
    let used: BTreeSet<&str> = code.iter().map(|(_, s)| s.as_str()).collect();
    for (at, s) in &code {
        let shaped = s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || ".-_".contains(c));
        if shaped && groups.contains(&group(s)) && !derived.contains(s.as_str()) {
            assert!(ids.contains(s.as_str()), "{at}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

/// Every catalog is sorted, and holds non-empty texts under ids of the catalog's shape.
#[test]
fn the_catalogs_are_well_formed() {
    let problems = CATALOGS.problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let english = [("en", CATALOGS.english)];
    for (lang, entries) in english.into_iter().chain(CATALOGS.languages()) {
        for (id, text) in entries {
            assert!(!text.trim().is_empty(), "{lang}.json: {id} has no text");
            assert!(
                id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || ".-_".contains(c)),
                "{lang}.json: `{id}` is no id"
            );
        }
    }
}

#[test]
fn texts_are_english_until_solidcraft_gives_a_language() {
    assert_eq!(language(), "en");
    assert_eq!(t("button.check"), "Check part");
    assert_eq!(CATALOGS.text("xx", "button.check"), "Check part");
    let forms = ("summary.hints.one", "summary.hints.other");
    assert_eq!(tn(forms, 1, &[]), "1 tip, advice only: see the table.");
    assert_eq!(tn(forms, 3, &[]), "3 tips, advice only: see the table.");
    assert_eq!(tf("finding.where", &[("place", &"{n}")]), "Where: {n}");
}

/// build.rs turns each JSON file into the table that [`CATALOGS`] serves: the same ids and the
/// same texts, sorted by id (CamCraftLabs#1107; the listener runs on half a fixed fuel, #566, so
/// the tables are made at compile time and no JSON is parsed while the plugin runs).
#[test]
fn the_served_table_is_the_json_file() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let mut served = vec![("en".to_string(), CATALOGS.english)];
    served.extend(CATALOGS.languages().map(|(l, e)| (l.to_string(), e)));
    let files = std::fs::read_dir(&dir).expect("locales").flatten();
    let mut count = 0;
    for path in files.map(|e| e.path()) {
        count += 1;
        let lang = path.file_stem().expect("name").to_string_lossy();
        let json = std::fs::read_to_string(&path).expect("file");
        let file: BTreeMap<String, Value> = serde_json::from_str(&json).expect("an object");
        let from_file: Vec<(&str, &str)> = file
            .iter()
            .filter(|(id, _)| !id.starts_with('_'))
            .map(|(id, v)| {
                (
                    id.as_str(),
                    v["text"].as_str().or(v.as_str()).expect("a text"),
                )
            })
            .collect();
        let table = served.iter().find(|(l, _)| *l == lang.to_ascii_lowercase());
        assert_eq!(from_file, table.expect("a table").1, "{lang}.json");
    }
    assert_eq!(count, served.len(), "a table without a file");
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
