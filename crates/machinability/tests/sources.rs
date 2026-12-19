//! The sources of the rule table (CamCraftLabs#97 item 5): a rule marked `source_checked`
//! gives one page for each book it names, and findings show the page once checked.

use machinability::rules::{Rules, book_rules, check_sources, parse_rules, rules};

const WEIGHTS: &str = r#""weights": { "will_fail": 25, "costly": 8, "note": 2, "repeat_factor": 0.25, "repeat_cap": 2.0, "impossible_score_cap": 39 }"#;

fn table(rule: &str) -> Rules {
    let json = format!(r#"{{ {WEIGHTS}, "rules": {{ "R": {rule} }} }}"#);
    match parse_rules(&json) {
        Ok(r) => r,
        Err(e) => panic!("{e}"),
    }
}

fn rule(source: &str, checked: bool, pages: &str) -> Rules {
    table(&format!(
        r#"{{ "severity": "costly", "title": "t", "why": "w", "source": "{source}", "source_checked": {checked}, "pages": {pages}, "suggestions": [] }}"#
    ))
}

#[test]
fn the_shipped_table_passes_the_source_check() {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(check_sources(&r), Vec::<String>::new());
}

#[test]
fn the_table_cites_books_for_thirty_five_rules() {
    // the thirteen first rules, the five of the web research pass (CamCraftLabs#33),
    // MACH-NEAR-TRAVEL (CamCraftLabs#278), MACH-COOLANT (CamCraftLabs#290),
    // MACH-EDGE-ROUND (CamCraftLabs#291), MACH-FINISH (CamCraftLabs#292),
    // MACH-FREEFORM-FINISH (CamCraftLabs#335), MACH-HOLD (CamCraftLabs#336),
    // MACH-EDGE-CHAMFER (CamCraftLabs#425), MACH-SHEET-HOLE (CamCraftLabs#641),
    // MACH-HOLE-EDGE (CamCraftLabs#612), MACH-SLOT-DEPTH (CamCraftLabs#639),
    // MACH-HOLE-SMALL (CamCraftLabs#637), MACH-THREAD-ENGAGE (CamCraftLabs#635),
    // MACH-SHEET-BEND (CamCraftLabs#642), MACH-HOLE-BORE (CamCraftLabs#638),
    // MACH-CBORE (CamCraftLabs#640), MACH-HARDEN (CamCraftLabs#617) and
    // MACH-HOLE-CROSS (CamCraftLabs#636)
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(book_rules(&r).len(), 35, "{:?}", book_rules(&r));
}

/// The rules whose first source was Bralla or Boothroyd and Knight (before CamCraftLabs#164)
/// cite that book again, from the library copy, with its printed page (CamCraftLabs#190).
#[test]
fn the_rules_that_first_cited_bralla_or_boothroyd_cite_them_with_a_page() {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let first = [
        (
            "MACH-SHARP-CORNER",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-SMALL-RADIUS",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-UNDERCUT",
            "Boothroyd and Knight, Fundamentals of Machining and Machine Tools (2nd ed.",
        ),
        (
            "MACH-SETUPS",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-DEEP-NARROW",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-DEEP-RADIUS",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-THIN-WALL",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-SMALL-FEATURE",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
        (
            "MACH-THIN-CYL-WALL",
            "Bralla (ed.), Design for Manufacturability Handbook (2nd ed.",
        ),
    ];
    for (id, book) in first {
        let rule = &r.rules[id];
        assert!(rule.source_checked, "{id}");
        let doc = rule.document();
        let at = doc
            .find(book)
            .unwrap_or_else(|| panic!("{id} does not cite {book}: {doc}"));
        // the book's own part of the document ends with its page
        let part = doc[at..].split("; ").next().unwrap_or("");
        assert!(
            part.contains(", p. ") || part.contains(", pp. "),
            "{id}: no page for {book}: {part}"
        );
        // the substitute of CamCraftLabs#164 stays next to it
        assert!(
            doc.contains("Chitale and Gupta") || doc.contains("Davim"),
            "{id}: {doc}"
        );
    }
}

#[test]
fn a_checked_rule_without_pages_is_refused() {
    let r = rule("Bralla, Handbook: corners", true, "[]");
    let problems = check_sources(&r);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("source_checked is true but it gives 0 page(s) for 1 book(s)"));
}

#[test]
fn a_checked_rule_with_two_books_needs_two_pages() {
    let r = rule(
        "Bralla, Handbook: walls; Altintas, Automation: chatter",
        true,
        r#"["5.47"]"#,
    );
    let problems = check_sources(&r);
    assert!(
        problems[0].contains("1 page(s) for 2 book(s)"),
        "{problems:?}"
    );
    let ok = rule(
        "Bralla, Handbook: walls; Altintas, Automation: chatter",
        true,
        r#"["5.47", "126"]"#,
    );
    assert!(check_sources(&ok).is_empty());
}

#[test]
fn an_empty_page_or_a_misaligned_list_is_refused_even_when_unchecked() {
    assert!(
        check_sources(&rule("Bralla, Handbook: walls", false, r#"[" "]"#))[0]
            .contains("empty page")
    );
    assert!(
        check_sources(&rule("A, B: c", false, r#"["1", "2"]"#))[0]
            .contains("2 page(s) for 1 book(s)")
    );
    assert!(check_sources(&rule("A, B: c", false, "[]")).is_empty());
}

#[test]
fn an_own_rule_needs_no_page_and_takes_none() {
    assert!(check_sources(&rule("Own rule: the part must fit", true, "[]")).is_empty());
    assert!(
        check_sources(&rule("Own rule: the part must fit", true, r#"["3"]"#))[0]
            .contains("own rule with pages")
    );
}

#[test]
fn the_pages_field_may_be_left_out() {
    let r = table(
        r#"{ "severity": "note", "title": "t", "why": "w", "source": "A, B: c", "source_checked": false, "suggestions": [] }"#,
    );
    assert!(r.rules["R"].pages.is_empty());
    assert!(check_sources(&r).is_empty());
}

#[test]
fn the_document_shows_the_pages_once_checked() {
    let unchecked = rule("Bralla, Handbook: corners", false, r#"["312"]"#);
    assert_eq!(
        unchecked.rules["R"].document(),
        "Bralla, Handbook: corners (page not yet checked)"
    );
    assert_eq!(unchecked.rules["R"].page(), None);

    let one = rule("Bralla, Handbook: corners", true, r#"["312"]"#);
    assert_eq!(
        one.rules["R"].document(),
        "Bralla, Handbook: corners, p. 312"
    );
    assert_eq!(one.rules["R"].page(), Some(312));

    let section = rule("Bralla, Handbook: corners", true, r#"["5.47"]"#);
    assert_eq!(
        section.rules["R"].document(),
        "Bralla, Handbook: corners, p. 5.47"
    );
    assert_eq!(
        section.rules["R"].page(),
        None,
        "a section page is not a plain number"
    );

    let two = rule(
        "Bralla, Handbook: walls; Altintas, Automation: chatter",
        true,
        r#"["5.47", "126"]"#,
    );
    assert_eq!(
        two.rules["R"].document(),
        "Bralla, Handbook: walls, p. 5.47; Altintas, Automation: chatter, p. 126"
    );
    assert_eq!(two.rules["R"].page(), None, "two books have no single page");

    let range = rule("A, B: c", true, r#"["868-875"]"#);
    assert_eq!(range.rules["R"].document(), "A, B: c, pp. 868-875");
    assert_eq!(
        range.rules["R"].page(),
        None,
        "a page range is not one page"
    );
    let list = rule("A, B: c", true, r#"["179, 181"]"#);
    assert_eq!(list.rules["R"].document(), "A, B: c, pp. 179, 181");

    let own = rule("Own rule: the part must fit", true, "[]");
    assert_eq!(own.rules["R"].document(), "Own rule: the part must fit");
}

#[test]
fn a_finding_carries_the_checked_page() {
    let r = rule("Bralla, Handbook: corners", true, r#"["312"]"#);
    let h = machinability::rules::hit(
        &r,
        machinability::rules::HitSpec {
            rule: "R",
            severity: None,
            what: "w".into(),
            detail: "d".into(),
            measure: None,
            extra: String::new(),
            faces: vec![],
            at: [0.0, 0.0, 0.0],
        },
    );
    assert_eq!(
        h.finding.why.source.document.as_deref(),
        Some("Bralla, Handbook: corners, p. 312")
    );
    assert_eq!(h.finding.why.source.page, Some(312));
}

/// CamCraftLabs#97 item 5 is done: every rule of the shipped table that cites a book has its
/// pages and `source_checked: true`. A new rule that cites a book needs its pages too.
/// The exceptions are listed here. MACH-HOLE-EDGE: nobody has read its pages yet (CamCraftLabs#612,
/// review of CamCraftLabs#629). It shows "(page not yet checked)" until someone reads the pages;
/// then remove the rule from this list. The Bralla and Bowman pages of MACH-HOLE-BORE,
/// MACH-HOLE-CROSS, MACH-HOLE-SMALL, MACH-SHEET-BEND, MACH-SHEET-HOLE and MACH-SLOT-DEPTH were read
/// from the library copies in CamCraftLabs#589. Future exceptions need review.
const PAGES_NOT_YET_READ: [&str; 1] = ["MACH-HOLE-EDGE"];

/// The rules that CamCraftLabs#589 checked against the library copies of Bralla (2nd ed.) and
/// Bowman, with the printed pages read there.
#[test]
fn the_rules_read_in_589_are_checked_with_their_pages() {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let read = [
        ("MACH-HOLE-BORE", "pp. 4.47, 4.52-4.53"),
        ("MACH-HOLE-CROSS", "pp. 4.49-4.50, 4.52"),
        ("MACH-HOLE-SMALL", "p. 4.50"),
        ("MACH-SHEET-BEND", "p. 3.62"),
        ("MACH-SHEET-HOLE", "pp. 3.27, 3.29-3.30, 3.32, 3.34"),
        ("MACH-SLOT-DEPTH", "p. 4.69"),
    ];
    for (id, page) in read {
        let rule = &r.rules[id];
        assert!(rule.source_checked, "{id}");
        let doc = rule.document();
        assert!(!doc.contains("not yet checked"), "{id}: {doc}");
        assert!(
            doc.contains("Design for Manufacturability Handbook (2nd ed."),
            "{id}"
        );
        assert!(doc.contains(page), "{id}: {doc}");
    }
}

#[test]
fn unchecked_book_rules_are_explicitly_tracked() {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let unchecked: Vec<&str> = book_rules(&r)
        .into_iter()
        .filter(|id| {
            let rule = &r.rules[*id];
            !rule.source_checked || rule.pages.is_empty()
        })
        .collect();
    assert_eq!(
        unchecked, PAGES_NOT_YET_READ,
        "rules without a checked page (see \"Checking the sources\" in docs/machinability.md)"
    );
    for id in PAGES_NOT_YET_READ {
        assert!(r.rules[id].document().ends_with("(page not yet checked)"));
    }
}

#[test]
fn an_unchecked_source_is_shown_as_not_yet_checked() {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    for id in PAGES_NOT_YET_READ {
        assert!(
            r.rules[id].document().ends_with("(page not yet checked)"),
            "{id}"
        );
    }
}

/// The rows of the checklist table in docs/machinability.md: id, books, pages, checked.
fn checklist_rows(docs: &str) -> Vec<Vec<String>> {
    let section = docs
        .split("### Checking the sources")
        .nth(1)
        .unwrap_or_else(|| panic!("docs/machinability.md has no source checklist"));
    let section = section.split("\n## ").next().unwrap_or("");
    section
        .lines()
        .filter(|l| l.starts_with("| MACH-"))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect()
}

/// The pages and the checked column of the docs checklist are those of `rules.json`, so the
/// docs cannot drift from the table that the findings print.
#[test]
fn the_docs_checklist_shows_the_pages_of_the_table() {
    let rows = checklist_rows(include_str!("../../../docs/machinability.md"));
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rows.len(), book_rules(&r).len(), "{rows:?}");
    for row in rows {
        assert_eq!(row.len(), 4, "{row:?}");
        let rule = r
            .rules
            .get(&row[0])
            .unwrap_or_else(|| panic!("{} is not in rules.json", row[0]));
        assert_eq!(row[2], rule.pages.join("; "), "pages of {}", row[0]);
        let checked = if rule.source_checked { "yes" } else { "no" };
        assert_eq!(row[3], checked, "checked column of {}", row[0]);
    }
}

#[test]
fn the_checklist_reader_takes_only_the_rule_rows() {
    let docs = "x\n### Checking the sources\n\n| Rule id | Books | Pages | Checked |\n|---|---|---|---|\n| MACH-A | B; C | 1; 2.3 | yes |\n\n## Score\n\n| MACH-Z | not | in | it |\n";
    assert_eq!(
        checklist_rows(docs),
        vec![vec!["MACH-A", "B; C", "1; 2.3", "yes"]]
    );
}

#[test]
fn the_docs_checklist_names_every_rule_that_cites_a_book() {
    let docs = include_str!("../../../docs/machinability.md");
    let section = docs
        .split("### Checking the sources")
        .nth(1)
        .unwrap_or_else(|| panic!("docs/machinability.md has no source checklist"));
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    for id in book_rules(&r) {
        assert!(
            section.contains(&format!("| {id} |")),
            "{id} is not in the checklist"
        );
    }
}
