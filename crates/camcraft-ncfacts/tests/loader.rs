//! Loader, key-rule and query tests on small hand-written fixtures (our own example facts).

use camcraft_ncfacts::{FactSet, Key, Query, parse_jsonl};

const A: &str = r#"{"control":"demo","subject":"G43","qualifier":"","predicate":"in_modal_group","object":"8","source":"Demo manual","pdf_page":3,"extractor":"person","verified":"yes","extracted_at":"2026-12-06"}"#;
const B: &str = r#"{"control":"demo","subject":"G49","qualifier":"","predicate":"cancels","object":"G43","note":"Turns tool length offset off.","source":"Demo manual","edition":"rev A","pdf_page":3,"extractor":"person","verified":"yes","extracted_at":"2026-12-06"}"#;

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
    let f = parse_jsonl(&format!("{B}\n"), None).unwrap();
    assert_eq!(serde_json::to_string(&f[0]).unwrap(), B);
}
