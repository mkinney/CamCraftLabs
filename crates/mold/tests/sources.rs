//! The mold rule table cites its sources: every rule that cites a book gives its printed page
//! and is checked or names the open question that asks for it, the open questions of section 10 of the research file are in the data as not
//! checked, and the table holds every rule of section 2 (CamCraftLabs#231).

use mold::rules::{PAGES_NOT_READ, book_rules, check_sources, parse_rules, rules};
use std::collections::BTreeSet;

const RESEARCH: &str = include_str!("../../../docs/decisions/226-mold-research.md");

/// A minimal rule table with one rule, for the negative tests.
fn table(rule: &str) -> String {
    format!(
        r#"{{"version": 1, "note": "test",
        "sources": {{"b": {{"kind": "book", "cite": "Author, A Book (Publisher, 2000)"}}}},
        "rules": {{"T-1": {rule}}},
        "service_tips": {{}},
        "open_questions": {{"OPEN-1": {{"section10": 1, "needs": "source", "source_checked": false, "question": "q"}}}}}}"#
    )
}

fn rule(source: &str, checked: bool, pages: &str) -> String {
    format!(
        r#"{{"severity": "costly", "title": "t", "why": "w", "numbers": "n", "processes": [],
        "source": "{source}", "source_checked": {checked}, "pages": {pages},
        "suggestions": [{{"fix": "f", "trade_off": "o"}}]}}"#
    )
}

fn problems(json: &str) -> Vec<String> {
    let r = parse_rules(json).expect("test table parses");
    check_sources(&r)
}

#[test]
fn the_shipped_rule_table_has_no_source_problem() {
    let r = rules().expect("rules.json parses");
    assert_eq!(check_sources(&r), Vec::<String>::new());
}

#[test]
fn every_rule_that_cites_a_book_gives_its_pages_and_is_checked_or_says_that_it_is_not() {
    // The rules whose pages were not read against the rule text. A rule leaves this list when
    // its pages are read.
    const NOT_READ: [&str; 4] = [
        "CAST-JUNCTION",
        "MOLD-HOLE-EDGE",
        "MOLD-GUSSET",
        "MOLD-SNAP-ROOT",
    ];
    let r = rules().expect("rules.json parses");
    let books = book_rules(&r);
    assert!(books.len() >= 40, "only {} book rules", books.len());
    for id in books {
        let rule = &r.rules[id];
        // a rule of PAGES_NOT_READ is said to the user as "page not yet checked", never hidden
        let read =
            !NOT_READ.contains(&id) && !PAGES_NOT_READ.iter().any(|(unread, _)| *unread == id);
        assert_eq!(rule.source_checked, read, "{id}");
        assert_eq!(rule.pages.len(), rule.sources().len(), "{id}");
        assert_eq!(!rule.document().contains("not yet checked"), read, "{id}");
    }
}

#[test]
fn mold_hole_edge_stays_unchecked_until_its_page_is_read() {
    // CamCraftLabs#613: the page 6-5 was taken from the issue, not re-read (OPEN-HOLE-EDGE-PAGE).
    let r = rules().expect("rules.json parses");
    let rule = &r.rules["MOLD-HOLE-EDGE"];
    assert!(!rule.source_checked);
    assert!(rule.open.iter().any(|q| q == "OPEN-HOLE-EDGE-PAGE"));
    assert!(r.open_questions.contains_key("OPEN-HOLE-EDGE-PAGE"));
    assert!(rule.document().contains("page not yet checked"));
}

#[test]
fn an_unchecked_book_rule_with_no_open_question_fails() {
    let unchecked = rule(
        "Author, A Book (Publisher, 2000), topic",
        false,
        r#"["12"]"#,
    );
    let p = problems(&table(&unchecked));
    assert!(
        p.iter().any(|e| e.contains("source_checked is false")),
        "{p:?}"
    );
    let with_open = unchecked.replace(r#""suggestions""#, r#""open": ["OPEN-1"], "suggestions""#);
    let p = problems(&table(&with_open));
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn a_book_rule_with_no_page_fails() {
    let p = problems(&table(&rule(
        "Author, A Book (Publisher, 2000), topic",
        true,
        "[]",
    )));
    assert!(p.iter().any(|e| e.contains("gives 0 page(s)")), "{p:?}");
}

#[test]
fn a_book_rule_that_is_not_checked_fails() {
    let p = problems(&table(&rule(
        "Author, A Book (Publisher, 2000), topic",
        false,
        r#"["12"]"#,
    )));
    assert!(
        p.iter().any(|e| e.contains("source_checked is false")),
        "{p:?}"
    );
}

#[test]
fn a_book_rule_that_is_not_checked_passes_when_an_open_question_asks_for_its_pages() {
    let json = table(&rule(
        "Author, A Book (Publisher, 2000), topic",
        false,
        r#"["12"], "open": ["OPEN-1"]"#,
    ));
    assert_eq!(problems(&json), Vec::<String>::new());
    let r = parse_rules(&json).expect("parses");
    assert!(
        r.rules["T-1"]
            .document()
            .ends_with("(page not yet checked)")
    );
    // A question for the owner does not ask for a page.
    let p = problems(&json.replace(r#""needs": "source""#, r#""needs": "owner""#));
    assert!(
        p.iter().any(|e| e.contains("source_checked is false")),
        "{p:?}"
    );
}

#[test]
fn a_book_rule_with_an_empty_page_fails() {
    let p = problems(&table(&rule(
        "Author, A Book (Publisher, 2000), topic",
        true,
        r#"[" "]"#,
    )));
    assert!(p.iter().any(|e| e.contains("empty page")), "{p:?}");
}

#[test]
fn a_book_that_is_not_in_the_registry_fails() {
    let p = problems(&table(&rule(
        "Someone, Another Book (2001), topic",
        true,
        r#"["3"]"#,
    )));
    assert!(p.iter().any(|e| e.contains("not in the registry")), "{p:?}");
}

#[test]
fn a_web_page_without_its_read_date_fails() {
    let p = problems(&table(&rule(
        "Maker, Guide, https://example.com/guide",
        true,
        r#"["Draft"]"#,
    )));
    assert!(
        p.iter().any(|e| e.contains("does not fit its source")),
        "{p:?}"
    );
}

#[test]
fn a_well_formed_book_rule_passes() {
    let json = table(&rule(
        "Author, A Book (Publisher, 2000), topic",
        true,
        r#"["12"]"#,
    ));
    assert_eq!(problems(&json), Vec::<String>::new());
    let r = parse_rules(&json).expect("parses");
    assert_eq!(
        r.rules["T-1"].document(),
        "Author, A Book (Publisher, 2000), topic, p. 12"
    );
}

#[test]
fn a_rule_with_unread_pages_cannot_claim_to_be_checked() {
    let unread = |checked: bool, open: &str| {
        let row = rule(
            "Author, A Book (Publisher, 2000), topic",
            checked,
            r#"["12"]"#,
        )
        .replace(
            r#""suggestions""#,
            &format!(r#""open": [{open}], "suggestions""#),
        );
        let json = table(&row)
            .replace("T-1", "MOLD-RIB-TIP")
            .replace("OPEN-1", "OPEN-RIB-TIP-PAGES");
        problems(&json)
    };
    let question = r#""OPEN-RIB-TIP-PAGES""#;
    assert_eq!(unread(false, question), Vec::<String>::new());
    for (checked, open) in [(true, question), (false, "")] {
        let p = unread(checked, open);
        assert!(p.iter().any(|e| e.contains("PAGES_NOT_READ")), "{p:?}");
    }
}

#[test]
fn an_open_question_that_is_checked_fails() {
    let json = table(&rule(
        "Author, A Book (Publisher, 2000), topic",
        true,
        r#"["12"]"#,
    ))
    .replace(
        r#""source_checked": false, "question""#,
        r#""source_checked": true, "question""#,
    );
    let p = problems(&json);
    assert!(
        p.iter()
            .any(|e| e.contains("open question cannot be checked")),
        "{p:?}"
    );
}

#[test]
fn the_open_questions_of_section_10_are_in_the_data_as_not_checked() {
    let r = rules().expect("rules.json parses");
    let items: BTreeSet<u32> = r.open_questions.values().map(|q| q.section10).collect();
    // Section 10 of the research file has items 1 to 8; 0 marks the ones the text check found.
    // An item that a later source answered is closed, and its rule cites that page: item 1, the
    // small-hole size of Rosato p. 750, by Ticona TDM-1 p. 62 (CamCraftLabs#610).
    let closed: [(u32, &str, &str); 1] = [(1, "MOLD-CORE-PIN", "Ticona")];
    for n in 1..=8 {
        if let Some((_, rule, by)) = closed.iter().find(|c| c.0 == n) {
            assert!(!items.contains(&n), "section 10 item {n} is closed");
            assert!(r.rules[*rule].source.contains(by), "{rule} cites {by}");
            continue;
        }
        assert!(
            items.contains(&n),
            "section 10 item {n} has no open question"
        );
    }
    assert!(r.open_questions.values().all(|q| !q.source_checked));
    let section10 = RESEARCH
        .split("### 10.")
        .nth(1)
        .expect("research file has section 10");
    let listed = section10
        .lines()
        .filter(|l| {
            l.trim_start()
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        })
        .count();
    assert_eq!(
        listed, 8,
        "section 10 of the research file changed; update the open questions"
    );
}

#[test]
fn the_table_holds_every_rule_of_section_2() {
    let r = rules().expect("rules.json parses");
    let section2 = RESEARCH
        .split("### 2. Rule list")
        .nth(1)
        .and_then(|s| s.split("### 3.").next())
        .expect("research file has section 2");
    let mut ids = BTreeSet::new();
    for word in section2.split(|c: char| !(c.is_ascii_uppercase() || c == '-')) {
        let word = word.trim_matches('-');
        if ["MOLD-", "CAST-", "RESIN-", "EPOXY-"]
            .iter()
            .any(|p| word.starts_with(p))
        {
            ids.insert(word.to_string());
        }
    }
    assert!(
        ids.len() >= 40,
        "found only {} rule ids in section 2",
        ids.len()
    );
    for id in &ids {
        assert!(
            r.rules.contains_key(id),
            "rule {id} of section 2 is not in rules.json"
        );
    }
}
