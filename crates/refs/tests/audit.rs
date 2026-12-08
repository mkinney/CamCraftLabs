// The audit of a refs file: clean room, private data, a public citation per record and copied
// text (CamCraftLabs#20). The bad records below are invented for the tests; no document text.
use refs::{Finding, audit_text};

fn clean(title: &str) -> String {
    format!(
        r#"{{"id": "tester2020note", "authors": ["Tester, T."], "title": "{title}", "year": 2020, "type": "article", "doi": "10.1234/abc", "publisher": "Example Press", "url": "https://doi.org/10.1234/abc", "topics": ["geometry"], "used_by": []}}"#
    )
}

fn checks_of(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.check).collect()
}

#[test]
fn clean_records_pass() {
    let first = clean("A note on toolpaths");
    let second = clean("Another clean note").replace("tester2020", "tester2021");
    let text = format!("{first}\n{second}\n");
    let (findings, records) = audit_text(&text);
    assert_eq!(records, 2);
    assert_eq!(findings, Vec::new(), "{findings:?}");
}

#[test]
fn the_published_refs_pass() {
    let (findings, records) = audit_text(include_str!("../../../data/refs/refs.jsonl"));
    assert_eq!(records, 106);
    assert_eq!(findings, Vec::new(), "{findings:?}");
}

#[test]
fn clean_room_text_fails() {
    for (title, why) in [
        ("Cutting with Fusion 360", "an Autodesk CAM product"),
        ("Probing with renishaw", "the probing vendor Renishaw"),
        (
            "A call G65 P9810 in the path",
            "a call to a vendor macro program number (O9000-O9999)",
        ),
        ("The post machine.cps output", "a CAM post-processor file"),
    ] {
        let (findings, _) = audit_text(&clean(title));
        assert_eq!(findings.len(), 1, "{title}: {findings:?}");
        assert_eq!(findings[0].check, "cleanroom", "{title}");
        assert_eq!(findings[0].field, "(line)");
        assert_eq!(findings[0].detail, why, "{title}");
    }
}

#[test]
fn private_data_fails() {
    for title in [
        "Notes to dev at the address dev@example.org",
        "A path like /Users/x/notes in a record",
        "A machine at 10.0.0.1 on the shop floor",
        "The builder at builder.local",
        "A key sk-abcdef0123456789 in the notes",
        "A token ghp_0123456789abcdefghij in the notes",
        "An AWS key AKIAABCDEFGHIJ123456",
        "A block PRIVATE KEY----- pasted in",
    ] {
        let (findings, _) = audit_text(&clean(title));
        assert_eq!(findings.len(), 1, "{title}: {findings:?}");
        assert_eq!(findings[0].check, "private", "{title}");
    }
    // Public addresses and hosts are not private data.
    let (findings, _) = audit_text(&clean("The web at 93.184.216.34 and example.org"));
    assert_eq!(findings, Vec::new(), "{findings:?}");
}

#[test]
fn copied_text_fails_but_a_citation_title_passes() {
    let eight = "one two three four five six seven eight";
    let seven = "one two three four five six seven";
    let twelve = "one two three four five six seven eight nine ten eleven twelve";
    let eleven = "one two three four five six seven eight nine ten eleven";

    // The title is the document's own words, quoted as a citation: exempt from the wording check.
    let long_title = (0..40)
        .map(|i| format!("word{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let (findings, _) = audit_text(&clean(&long_title));
    assert_eq!(findings, Vec::new(), "{findings:?}");

    // A publisher of eleven words is a name, not a passage; twelve is too many.
    let mut text = clean("A note").replace("Example Press", eleven);
    assert_eq!(audit_text(&text).0, Vec::new(), "{text}");
    text = clean("A note").replace("Example Press", twelve);
    let (findings, _) = audit_text(&text);
    assert_eq!(checks_of(&findings), ["wording"], "{findings:?}");
    assert_eq!(findings[0].field, "publisher");

    // The metadata fields are bounded at eight words.
    let (findings, _) = audit_text(&clean("A note").replace("Tester, T.", eight));
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].check, "wording");
    assert_eq!(findings[0].field, "authors[0]");
    let (findings, _) = audit_text(&clean("A note").replace("Tester, T.", seven));
    assert_eq!(findings, Vec::new(), "{findings:?}");

    let (findings, _) = audit_text(
        &clean("A note")
            .replace("\"geometry\"", &format!("\"{eight}\""))
            .replace("\"Example Press\"", "\"Edition Press\"")
            .replace(
                "\"type\": \"article\"",
                &format!("\"type\": \"book\", \"edition\": \"{eight}\""),
            ),
    );
    assert_eq!(checks_of(&findings), ["wording", "wording"], "{findings:?}");
    let mut fields: Vec<&str> = findings.iter().map(|f| f.field.as_str()).collect();
    fields.sort();
    assert_eq!(fields, ["edition", "topics[0]"], "{findings:?}");
}

#[test]
fn a_record_needs_a_public_citation() {
    // No key at all.
    let text = r#"{"id": "tester2020note", "authors": ["Tester, T."], "title": "A note", "year": 2020, "type": "article", "publisher": "Example Press", "topics": [], "used_by": []}"#;
    let (findings, _) = audit_text(text);
    assert_eq!(checks_of(&findings), ["citation"], "{findings:?}");
    assert_eq!(findings[0].field, "doi");

    // A url that is not the landing page of the key.
    let (findings, _) = audit_text(
        &clean("A note").replace("https://doi.org/10.1234/abc", "https://example.org/wrong"),
    );
    assert_eq!(checks_of(&findings), ["citation"], "{findings:?}");
    assert_eq!(findings[0].field, "url");

    // An ISBN-only record: any https page will do.
    let isbn_book = r#"{"id": "tester2020note", "authors": ["Tester, T."], "title": "A note", "year": 2020, "type": "book", "isbn": "978-3-030-12345-1", "publisher": "Example Press", "url": "https://example.org/book", "topics": [], "used_by": []}"#;
    assert_eq!(audit_text(isbn_book).0, Vec::new());
    let bad = isbn_book.replace("https://example.org/book", "http://example.org/book");
    let (findings, _) = audit_text(&bad);
    assert_eq!(checks_of(&findings), ["citation"], "{findings:?}");
}

#[test]
fn format_findings_name_the_line() {
    let text = format!("{}\n{{\"id\": \n{}\n", clean("A note"), clean("A note"));
    let (findings, records) = audit_text(&text);
    assert_eq!(records, 3);
    let broken: Vec<&Finding> = findings.iter().filter(|f| f.check == "format").collect();
    assert_eq!(broken.len(), 2, "{findings:?}");
    assert_eq!(broken[0].line, 2, "the broken line");
    assert_eq!(broken[1].line, 3, "the duplicate id");
    assert!(broken[1].detail.contains("duplicate id"));

    // An empty id is a format finding too.
    let (findings, _) = audit_text(&clean("A note").replace("\"tester2020note\"", "\"\""));
    assert_eq!(checks_of(&findings), ["format"], "{findings:?}");
    assert_eq!(findings[0].field, "id");
}

#[test]
fn a_broken_line_is_still_checked_for_clean_room_and_private_data() {
    let text = "not json at all, with renishaw and dev@example.org\n";
    let (findings, records) = audit_text(text);
    assert_eq!(records, 1);
    assert_eq!(
        checks_of(&findings),
        ["cleanroom", "private", "format"],
        "{findings:?}"
    );
}

#[test]
fn an_accented_title_with_a_drive_path_still_finds_the_path() {
    // A char index used as a byte index into the line used to panic the audit (review B3).
    let line = r#"{"id":"x","authors":[],"title":"ééééééa:/users/q","year":2020,"type":"article","publisher":"p","doi":"10.1234/x"}"#;
    let (findings, records) = audit_text(line);
    assert_eq!(records, 1);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].check, "private");
    assert!(findings[0].detail.contains("users"), "{:?}", findings[0]);
}

#[test]
fn a_host_finding_names_the_whole_host_after_accented_text() {
    // A byte offset used as a char count used to name the wrong substring (review N2).
    let (findings, _) = audit_text(&clean("The builder at café machine.local"));
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].check, "private");
    assert_eq!(findings[0].detail, "a private host name (machine.local)");
}

#[test]
fn folded_text_cannot_hide_a_cleanroom_term() {
    // A soft hyphen and a run of spaces are folded, as the ncfacts audit folds them
    // (review N3).
    for (title, why) in [
        (
            "Cutting with Ren\u{ad}ishaw probes",
            "the probing vendor Renishaw",
        ),
        (
            "Cutting with Ren\u{200b}ishaw probes",
            "the probing vendor Renishaw",
        ),
        ("A probe  macro in the path", "a probing macro"),
        // A no-break space between the words is whitespace like any other (review N1, round 2).
        ("A probe\u{a0}macro in the path", "a probing macro"),
    ] {
        let (findings, _) = audit_text(&clean(title));
        assert_eq!(findings.len(), 1, "{title:?}: {findings:?}");
        assert_eq!(findings[0].check, "cleanroom", "{title:?}");
        assert_eq!(findings[0].detail, why, "{title:?}");
    }
}
