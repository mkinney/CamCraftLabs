//! The text catalog of the crate (CamCraftLabs#711): no text is written in the code, every id in
//! the code has a text, and every text of the catalog is used.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;
mod data_ids;

use code_text::{literals, reads_as_text, sources};
use machinability::text::{CATALOGS, language, tf};
use std::collections::BTreeSet;
use std::path::Path;

/// Words in the code that no user reads there. They are compared with the words of a data file (the
/// start of a source that is our own rule in rules/*.json, the list groups of materials.json), or
/// they are a selector of the page's style.
const NO_TEXTS: [(&str, &str); 12] = [
    ("page.rs", ".cp svg"),
    // CSS mapping from SVG presentation attributes to theme variables, not displayed words.
    (
        "pictures.rs",
        r#"{scope} [{attr}=\"{}\"]{{{attr}:var(--{})}}"#,
    ),
    ("rules.rs", "Own rule"),
    ("holdways.rs", "Own rule"),
    ("material_list.rs", "Aluminium"),
    ("material_list.rs", "Copper alloys"),
    ("material_list.rs", "Steel"),
    ("material_list.rs", "Stainless"),
    ("material_list.rs", "Cast iron"),
    ("material_list.rs", "Titanium and nickel alloys"),
    ("material_list.rs", "Plastics"),
    ("material_list.rs", "Wood and composites"),
    // The assertion of the unit tests of src/text.rs: the forms table of CamCraftLabs#1106.
    ("text.rs", "`{id}` counts but is not in COUNTED"),
];

/// Every literal of the crate's code as (file, line, literal), without its unit tests.
fn code() -> Vec<(String, usize, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for path in sources(&src) {
        let name = path.strip_prefix(&src).expect("in src");
        let name = name.to_string_lossy().replace('\\', "/");
        if name.ends_with("tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("source");
        for (line, literal) in literals(&text) {
            out.push((name.clone(), line, literal));
        }
    }
    assert!(out.len() > 1000, "only {} literals found", out.len());
    out
}

/// True for a text; a path in a serde attribute (`Option::is_none`) is none, and neither is the
/// markup or the style of a page or a picture.
fn is_text(literal: &str) -> bool {
    let path = literal.contains("::") && !literal.contains(' ');
    let style = literal.starts_with(":root{");
    !path && !style && reads_as_text(&without_tags(literal))
}

/// `literal` with a space for each HTML or SVG tag, and the attributes that a reader sees or
/// hears (`title`, `aria-label`, `alt`) kept as text.
fn without_tags(literal: &str) -> String {
    let plain = literal.replace("\\\"", "\"");
    let (mut out, mut rest) = (String::new(), plain.as_str());
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        let tag = after.starts_with(|c: char| c.is_ascii_alphabetic() || "/!".contains(c));
        match after.split_once('>').filter(|_| tag) {
            Some((inside, tail)) => {
                for name in [" title=\"", " aria-label=\"", " alt=\""] {
                    let value = inside.split_once(name).map(|(_, v)| v);
                    out.push(' ');
                    out.push_str(value.and_then(|v| v.split('"').next()).unwrap_or_default());
                }
                rest = tail;
            }
            None => {
                out.push('<');
                rest = after;
            }
        }
    }
    out + rest
}

#[test]
fn markup_is_no_text_but_the_words_in_it_are() {
    for markup in [
        r#"<rect class="mv-bg" width="{W}"/>"#,
        r#"<th class=\"num\">{}</th><td title=\"{}\">{}</td>"#,
        "<details><summary>{places}</summary>",
        "<!DOCTYPE html>\n<html lang=\"{}\"><title>{}</title>",
        ":root{color-scheme:light dark;--bg:#ffffff} body{margin:1.5em auto}",
    ] {
        assert!(!is_text(markup), "{markup}");
    }
    for text in [
        "<tr><th>Total</th>",
        "<!DOCTYPE html><title>The part</title>",
        r#"<td title=\"Points off\">{}</td>"#,
        r#"<svg role="img" aria-label="Close-up of {n}">"#,
        "less than {a} < {b}",
    ] {
        assert!(is_text(text), "{text}");
    }
}

#[test]
fn no_text_is_written_in_the_code() {
    let code = code();
    let wrong: Vec<String> = code
        .iter()
        .filter(|(_, _, s)| is_text(s))
        .filter(|(file, _, s)| !NO_TEXTS.contains(&(file.as_str(), s.as_str())))
        .map(|(file, line, s)| format!("{file}:{line}: \"{s}\""))
        .collect();
    assert!(
        wrong.is_empty(),
        "move these texts to src/text/en/:\n{}",
        wrong.join("\n")
    );
    for (file, word) in NO_TEXTS {
        let still = code.iter().any(|(f, _, s)| f == file && s == word);
        assert!(still, "{file} has no \"{word}\" in its code: take it out");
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
    let used: BTreeSet<&str> = code.iter().map(|(_, _, s)| s.as_str()).collect();
    for (file, line, s) in &code {
        // `fix.json` is a file, not an id of the group `fix`.
        let shaped = s.contains('.')
            && !s.ends_with(".json")
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || "._".contains(c));
        if shaped && groups.contains(&group(s)) && !is_a_form_of_an_english_pair(s, &ids) {
            assert!(ids.contains(s.as_str()), "{file}:{line}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

#[test]
fn the_catalogs_are_well_formed() {
    // Another language's catalog may also hold the texts of the data files (CamCraftLabs#711).
    let problems = data_ids::catalog_problems(&CATALOGS);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A placeholder that the code does not fill stays in the text, so no finding may show one.
#[test]
fn every_placeholder_of_a_finding_is_filled() {
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability/parts");
    let settings = machinability::Settings {
        // Exercise coolant text too: flood satisfies every material and yields no finding.
        coolant: machinability::coolant::Coolant::Dry,
        directions: machinability::settings::parse_directions("6").expect("directions"),
        ..Default::default()
    };
    let mut seen = 0;
    for entry in std::fs::read_dir(parts).expect("parts") {
        let path = entry.expect("entry").path();
        let path = path.to_string_lossy();
        if !path.ends_with(".brep.json") {
            continue;
        }
        let a = machinability::analyze_file(&path, &settings).expect("analysis");
        for f in &a.report.findings {
            let text = format!("{f:?}");
            for name in CATALOGS
                .english
                .iter()
                .flat_map(|(_, t)| findings::catalog::placeholders(t))
            {
                assert!(!text.contains(&format!("{{{name}}}")), "{path}: {text}");
            }
            seen += 1;
        }
    }
    assert!(seen > 50, "only {seen} findings");
}

#[test]
fn texts_are_english_until_a_caller_gives_a_language() {
    assert_eq!(language(), "en");
    assert_eq!(
        tf("wall.what", &[("face", &3), ("t", &"0.50")]),
        "face 3 is 0.50 mm thick"
    );
    assert_eq!(
        CATALOGS.text("xx", "corner.sharp.measure"),
        "inside radius 0 mm"
    );
}
