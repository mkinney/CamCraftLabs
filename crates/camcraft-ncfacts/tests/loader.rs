//! Loader, key-rule and query tests on small hand-written fixtures (our own example facts).

use camcraft_ncfacts::{FactSet, Key, Query, Trust, parse_jsonl};

const A: &str = r#"{"control":"demo","subject":"G43","qualifier":"","predicate":"in_modal_group","object":"8","source":"Demo manual","pdf_page":3,"extractor":"person","verified":"yes","extracted_at":"2026-12-06"}"#;
const B: &str = r#"{"control":"demo","subject":"G49","qualifier":"","predicate":"cancels","object":"G43","note":"Turns tool length offset off.","source":"Demo manual","edition":"rev A","pdf_page":3,"extractor":"person","verified":"yes","extracted_at":"2026-12-06"}"#;

const V1: &str = r#"{"control":"demo","subject":"G43","qualifier":"","predicate":"takes_word","object":"H","source":"Demo manual","edition":"rev A","url":"https://example.org/demo-manual","pdf_page":12,"printed_page":14,"source_sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","extractor":"person","trust":"page-checked","extracted_at":"2026-12-06"}"#;

fn two() -> String {
    format!("{A}\n{B}\n")
}

#[test]
fn parses_sorted_file() {
    let f = parse_jsonl(&two(), Some("demo")).unwrap();
    assert_eq!(f.len(), 2);
    assert_eq!(f[0].note, None);
    assert_eq!(f[1].edition.as_deref(), Some("rev A"));
}

#[test]
fn rejects_unsorted_and_duplicate() {
    let e = parse_jsonl(&format!("{B}\n{A}\n"), None).unwrap_err();
    assert!(e.to_string().contains("sorts before"), "{e}");
    let e = parse_jsonl(&format!("{A}\n{A}\n"), None).unwrap_err();
    assert!(e.to_string().contains("duplicates"), "{e}");
}

#[test]
fn rejects_wrong_control_for_file() {
    let e = parse_jsonl(&two(), Some("other")).unwrap_err();
    assert!(e.to_string().contains("does not match file"), "{e}");
}

#[test]
fn rejects_bad_fields() {
    let cases = [
        (A.replace("\"8\"", "\"\""), "object is empty"),
        (
            A.replace("in_modal_group", "InModalGroup"),
            "not snake_case",
        ),
        (A.replace("2026-12-06", "06.12.2026"), "not YYYY-MM-DD"),
        (A.replace("\"pdf_page\":3", "\"pdf_page\":0"), "pdf_page"),
        (A.replace("\"yes\"", "\"maybe\""), "unknown variant"),
        (A.replace("\"G43\"", "\" G43\""), "leading or trailing"),
        (A.replace('}', ",\"extra\":1}"), "unknown field"),
        (
            A.replace("\"qualifier\":\"\",", ""),
            "missing field `qualifier`",
        ),
        (A.replace("2026-12-06", "2026-02-31"), "not YYYY-MM-DD"),
    ];
    for (line, want) in cases {
        let e = parse_jsonl(&format!("{line}\n"), None).unwrap_err();
        assert!(e.to_string().contains(want), "{want}: {e}");
        assert!(e.to_string().starts_with("line 1"), "{e}");
    }
}

#[test]
fn rejects_empty_line() {
    let e = parse_jsonl(&format!("{A}\n\n{B}\n"), None).unwrap_err();
    assert!(e.to_string().contains("line 2: empty line"), "{e}");
}

#[test]
fn rejects_crlf_and_missing_final_newline() {
    let e = parse_jsonl(&format!("{A}\r\n{B}\r\n"), None).unwrap_err();
    assert!(e.to_string().contains("line 1: carriage return"), "{e}");
    let e = parse_jsonl(&format!("{A}\n{B}"), None).unwrap_err();
    assert!(
        e.to_string().contains("line 2: no newline at end of file"),
        "{e}"
    );
    assert!(parse_jsonl("", None).unwrap().is_empty());
}

#[test]
fn queries() {
    let facts = parse_jsonl(&two(), None).unwrap();
    let set = FactSet::from_facts(facts).unwrap();
    assert_eq!(set.controls(), vec!["demo"]);
    assert_eq!(set.query(&Query::new()).count(), 2);
    assert_eq!(set.query(&Query::new().control("none")).count(), 0);
    assert_eq!(set.query(&Query::new().control("demo")).count(), 2);
    // The subject matches without regard to case; the other fields match exactly.
    assert_eq!(set.query(&Query::new().subject("g49")).count(), 1);
    assert_eq!(set.query(&Query::new().predicate("Cancels")).count(), 0);
    let q = Query::new().predicate("cancels").object("G43");
    let hit: Vec<_> = set.query(&q).collect();
    assert_eq!(hit.len(), 1);
    assert_eq!(
        (hit[0].source.as_str(), hit[0].pdf_page),
        ("Demo manual", 3)
    );
    let key = Key {
        control: "demo",
        subject: "G43",
        qualifier: "",
        predicate: "in_modal_group",
    };
    assert_eq!(set.by_key(key).next().map(|f| f.object.as_str()), Some("8"));
}

#[test]
fn loads_a_directory_and_names_the_bad_file() {
    let dir = std::env::temp_dir().join(format!("camcraft-ncfacts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("demo.jsonl"), two()).unwrap();
    std::fs::write(dir.join("notes.txt"), "not a data file").unwrap();
    let set = FactSet::load(&dir).unwrap();
    assert_eq!(set.len(), 2);
    std::fs::write(dir.join("other.jsonl"), format!("{A}\n")).unwrap();
    let e = FactSet::load(&dir).unwrap_err().to_string();
    assert!(
        e.contains("other.jsonl:1: ") && e.contains("does not match file"),
        "{e}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
    let e = FactSet::load(&dir).unwrap_err();
    assert!(e.to_string().contains("cannot read"), "{e}");
}

#[test]
fn round_trip_keeps_line() {
    // A v0 line reads as page-checked and re-emits as the v1 `trust` field.
    let v1 = B.replace("\"verified\":\"yes\"", "\"trust\":\"page-checked\"");
    let f = parse_jsonl(&format!("{B}\n"), None).unwrap();
    assert_eq!(serde_json::to_string(&f[0]).unwrap(), v1);
    // A v1 line round-trips unchanged.
    let f = parse_jsonl(&format!("{v1}\n"), None).unwrap();
    assert_eq!(serde_json::to_string(&f[0]).unwrap(), v1);
}

#[test]
fn v0_verified_reads_as_page_checked() {
    let f = parse_jsonl(&format!("{A}\n"), None).unwrap();
    assert_eq!(f[0].trust, Trust::PageChecked);
}

#[test]
fn reads_every_trust_level() {
    for (field, want) in [
        ("\"trust\":\"page-checked\"", Trust::PageChecked),
        (
            "\"trust\":\"independent-extraction-agrees\"",
            Trust::IndependentExtractionAgrees,
        ),
        ("\"trust\":\"machine-confirmed\"", Trust::MachineConfirmed),
        ("\"verified\":\"yes\"", Trust::PageChecked),
    ] {
        let line = V1.replace("\"trust\":\"page-checked\"", field);
        let f = parse_jsonl(&format!("{line}\n"), None).unwrap();
        assert_eq!(f[0].trust, want, "{field}");
    }
}

#[test]
fn each_trust_value_is_read_only_under_its_own_key() {
    // The v1 schema allows the three levels under `trust` and `yes` under
    // `verified` only; the loader is as strict as the schema (CamCraftLabs#91).
    let cases = [
        (
            V1.replace("\"trust\":\"page-checked\"", "\"trust\":\"yes\""),
            "unknown variant",
        ),
        (
            V1.replace(
                "\"trust\":\"page-checked\"",
                "\"verified\":\"machine-confirmed\"",
            ),
            "expected `yes`",
        ),
        (
            V1.replace(
                "\"trust\":\"page-checked\"",
                "\"trust\":\"page-checked\",\"verified\":\"yes\"",
            ),
            "not both",
        ),
    ];
    for (line, want) in cases {
        let e = parse_jsonl(&format!("{line}\n"), None).unwrap_err();
        assert!(e.to_string().contains(want), "{want}: {e}");
    }
}

#[test]
fn reads_v1_citation_fields() {
    let f = parse_jsonl(&format!("{V1}\n"), None).unwrap();
    let f = &f[0];
    assert_eq!(f.url.as_deref(), Some("https://example.org/demo-manual"));
    assert_eq!(f.printed_page, Some(14));
    assert_eq!(f.citation_page(), 14);
    assert_eq!(
        f.source_sha256.as_deref(),
        Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
    );
    assert_eq!(f.citation(), "Demo manual rev A p.14");
}

#[test]
fn citation_falls_back_and_drops_unknown_edition() {
    let no_edition = V1.replace("\"edition\":\"rev A\",", "");
    let f = parse_jsonl(&format!("{no_edition}\n"), None).unwrap();
    assert_eq!(f[0].citation(), "Demo manual p.14");
    let no_printed = V1.replace("\"printed_page\":14,", "");
    let f = parse_jsonl(&format!("{no_printed}\n"), None).unwrap();
    assert_eq!(f[0].citation_page(), 12);
    assert_eq!(f[0].citation(), "Demo manual rev A p.12");
}

#[test]
fn rejects_bad_v1_fields() {
    let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let cases = [
        (
            V1.replace("https://example.org/demo-manual", "http://example.org/m"),
            "not an https link",
        ),
        (
            V1.replace(
                hash,
                "0123456789ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef",
            ),
            "64 lower-case hex",
        ),
        (V1.replace(hash, "0123"), "64 lower-case hex"),
        (
            V1.replace("\"printed_page\":14", "\"printed_page\":0"),
            "printed_page",
        ),
        (
            V1.replace("\"trust\":\"page-checked\"", "\"trust\":\"trusted\""),
            "unknown variant",
        ),
    ];
    for (line, want) in cases {
        let e = parse_jsonl(&format!("{line}\n"), None).unwrap_err();
        assert!(e.to_string().contains(want), "{want}: {e}");
    }
}
