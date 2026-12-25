//! The text catalog (CamCraftLabs#711): no user-visible text is written in the code, every id in
//! the code is in the catalog and every text of the catalog is used. The scan of the code is
//! tested in the Moldability plugin's tests/text.rs.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;

use code_text::{literals, reads_as_text, sources};
use machinability_plugin::text::{CATALOGS, language, t, tf, tn};
use std::collections::BTreeSet;
use std::path::Path;

/// The start of a line for SolidCraft's log: not translated, so that a bug report can be read.
const LOG: &str = "machinability: ";

/// Literals that read as words and that no user of the panel sees as a text to translate.
const NOT_SHOWN: [(&str, &str); 21] = [
    (
        "Machinability",
        "the plugin's name, the same in every language",
    ),
    ("Inspect", "SolidCraft's own name of its ribbon tab"),
    (
        "entry `{name}` has no name",
        "only while the plugin is packaged",
    ),
    (
        "entry `{name}` has no ribbon label",
        "only while the plugin is packaged",
    ),
    (
        "Machinability corner test",
        "the name of a feature that the same run deletes",
    ),
    ("no such file", "SolidCraft's error, to know it"),
    (
        "edge between face ",
        "the machinability crate's place, to shorten it",
    ),
    (
        " and face ",
        "the machinability crate's place, to shorten it",
    ),
    ("faces ", "the same place, shortened"),
    (" and ", "the same place, shortened"),
    (
        "Score ",
        "the English score that version 0.2.0 kept, to know it",
    ),
    (
        r#"score>=70 setups<=2 no \"cannot be made\""#,
        "a requirement as it is typed",
    ),
    ("no findings", "a requirement as it is typed"),
    (r#"no \"cannot be made\""#, "a requirement as it is typed"),
    ("no {s}", "a requirement as it is typed"),
    ("no {id}", "a requirement as it is typed"),
    ("cannot be made", "a requirement as it is typed"),
    ("cannot be made as designed", "a requirement as it is typed"),
    ("will fail", "a requirement as it is typed"),
    (
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        "a time, the same in every language",
    ),
    (
        "`{id}` counts but is not in COUNTED",
        "the assertion of the unit tests of src/text.rs, CamCraftLabs#1106",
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
        .filter(|(_, s)| reads_as_text(s) && !s.starts_with(LOG))
        .filter(|(_, s)| !NOT_SHOWN.iter().any(|(known, _)| known == s))
        .map(|(at, s)| format!("{at}: \"{s}\""))
        .collect();
    assert!(
        wrong.is_empty(),
        "move these texts to src/text/en.rs:\n{}",
        wrong.join("\n")
    );
    for (known, _) in NOT_SHOWN {
        assert!(code.iter().any(|(_, s)| s == known), "not used: {known}");
    }
}

/// `x.few` and `x.many` are the forms of the counted pair `x.one`/`x.other` in a language whose
/// counts need them (CamCraftLabs#1106): the code of the forms table names the forms, and the
/// English catalog holds the pair, not the forms.
fn is_a_form_of_an_english_pair(id: &str, ids: &BTreeSet<&str>) -> bool {
    let base = id.strip_suffix(".few").or_else(|| id.strip_suffix(".many"));
    base.is_some_and(|base| {
        ids.contains(&format!("{base}.one").as_str())
            && ids.contains(&format!("{base}.other").as_str())
    })
}

#[test]
fn every_id_in_the_code_has_a_text_and_every_text_is_used() {
    let ids: BTreeSet<&str> = CATALOGS.english.iter().map(|(id, _)| *id).collect();
    let group = |id: &str| id.split('.').next().unwrap_or_default().to_string();
    let groups: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
    let code = code();
    let used: BTreeSet<&str> = code.iter().map(|(_, s)| s.as_str()).collect();
    for (at, s) in &code {
        let shaped = s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || ".-_".contains(c));
        if shaped && groups.contains(&group(s)) && !is_a_form_of_an_english_pair(s, &ids) {
            assert!(ids.contains(s.as_str()), "{at}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

#[test]
fn the_catalogs_are_well_formed() {
    let problems = CATALOGS.problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn texts_are_english_until_solidcraft_gives_a_language() {
    assert_eq!(language(), "en");
    assert_eq!(t("button.rate"), "Rate again");
    assert_eq!(CATALOGS.text("xx", "button.rate"), "Rate again");
    let forms = ("row.places.one", "row.places.other");
    assert_eq!(tn(forms, 1, &[]), "1 place");
    assert_eq!(tn(forms, 72, &[]), "72 places");
    assert_eq!(tf("error.reply", &[("reason", &"{n}")]), "reply: {n}");
}
