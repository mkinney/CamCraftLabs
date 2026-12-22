//! Rule-table diagnostics retain their English wording and use catalog lookup (CamCraftLabs#711).
//! Provenance: regression expectations from our rule-table implementation before extraction.
#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;
mod markup;

use mold::rules::{check_sources, parse_rules, rules};

#[test]
fn rule_diagnostics_keep_context_and_order() {
    let mut table = rules().expect("table");
    assert_eq!(
        table.limit("missing", "size").expect_err("missing"),
        "mold rules.json: missing has no limit 'size'"
    );
    table.rules.clear();
    table.service_tips.clear();
    table.open_questions.clear();
    table.sources.clear();
    table.sources.insert(
        "bad".into(),
        mold::rules::SourceEntry {
            cite: "https://example.invalid".into(),
            kind: "unknown".into(),
        },
    );
    assert_eq!(
        check_sources(&table),
        [
            "source bad: unknown kind unknown",
            "source bad: kind unknown does not match its cite",
        ]
    );
    assert_eq!(
        parse_rules("[]").expect_err("object required"),
        "mold rules.json: invalid length 0, expected struct Rules with 6 elements at line 1 column 2"
    );
}

/// A data error names its table as before the move: "mold rules: ...", and so on.
#[test]
fn table_names_keep_their_wording() {
    for (id, want) in [
        ("rules.table.rules", "mold rules"),
        ("rules.table.sources", "mold sources"),
        ("rules.table.open_questions", "mold open_questions"),
    ] {
        assert_eq!(mold::catalog::t(id), want);
    }
}

#[test]
fn citation_keeps_its_unchecked_marker_and_page_formatting() {
    let mut table = rules().expect("table");
    let rule = table.rules.values_mut().next().expect("rule");
    rule.source = "Sample book".into();
    rule.source_checked = false;
    assert_eq!(rule.document(), "Sample book (page not yet checked)");
    rule.source_checked = true;
    for (page, want) in [
        ("5", "p. 5"),
        ("5-7", "pp. 5-7"),
        ("6-5", "p. 6-5"),
        ("PDF p. 4", "PDF p. 4"),
    ] {
        rule.pages = vec![page.into()];
        assert_eq!(rule.document(), format!("Sample book, {want}"));
    }
}

#[test]
fn rule_text_stays_in_the_catalog() {
    assert!(
        !code_text::sources(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src"
        )))
        .is_empty()
    );
    let source = include_str!("../src/rules.rs");
    let wrong: Vec<_> = code_text::literals(source)
        .into_iter()
        .filter(|(_, s)| {
            markup::is_text(s) && !["section ", "Own rule", "read 20"].contains(&s.as_str())
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "move rule text into the catalog: {wrong:?}"
    );
}
