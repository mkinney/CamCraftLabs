// Round-trip tests for RIS import and CSL-JSON import and export; CamCraftLabs#94.
use refs::{Ref, export_csl, import_csl, import_ris, parse_jsonl};

const RIS: &str = "TY  - JOUR
AU  - Bahloul, Elhachemi
AU  - Guerraiche, Khelifa
T1  - Automatic Call of CPO Toolpaths without Uncut Regions
PY  - 2024/03/01/
DO  - https://doi.org/10.48084/etasr.7669
JO  - Engineering, Technology & Applied Science Research
KW  - toolpath
ER  - 
TY  - BOOK
AU  - Knuth, Donald E.
T1  - The Art of Computer Programming
PY  - 1997
SN  - 978-0-201-89683-1
PB  - Addison-Wesley
ET  - 3
ER  - 
TY  - JOUR
AU  - Nobody, A.
T1  - A record without a public identifier
PY  - 2020
PB  - Nobody
ER  - 
TY  - UNKNOWN
AU  - Somebody, B.
T1  - A record with an unknown type
PY  - 2020
DO  - 10.1000/unknown
PB  - Somebody
ER  - ";

const CSL: &str = r#"[
  {
    "id": "local-key",
    "type": "article-journal",
    "title": "Automatic Call of CPO Toolpaths without Uncut Regions",
    "author": [{"family": "Bahloul", "given": "Elhachemi"}],
    "issued": {"date-parts": [[2024, 3, 1]]},
    "DOI": "https://doi.org/10.48084/etasr.7669",
    "publisher": "Example Press",
    "keyword": ["toolpath"]
  },
  {
    "type": "report",
    "title": "A Preprint with an Archive Location",
    "author": [{"literal": "Example, C."}],
    "issued": "2024",
    "archive": "arXiv",
    "archive_location": "arXiv:2401.00001"
  }
] "#;

const CSL_ONE: &str = r#"{
  "id": "local-key",
  "type": "article-journal",
  "title": "Automatic Call of CPO Toolpaths without Uncut Regions",
  "author": [{"family": "Bahloul", "given": "Elhachemi"}],
  "issued": {"date-parts": [[2024, 3, 1]]},
  "DOI": "https://doi.org/10.48084/etasr.7669",
  "publisher": "Example Press",
  "keyword": ["toolpath"]
}"#;

const PUBLISHED: &str = include_str!("../../../data/refs/refs.jsonl");

#[test]
fn ris_imports_records_and_names_what_it_skips() {
    let got = import_ris(RIS).expect("RIS parses");
    assert_eq!(got.refs.len(), 2);
    assert_eq!(got.skipped.len(), 2);
    assert!(got.skipped[0].starts_with("record 3: no public citation"));
    assert!(got.skipped[1].starts_with("record 4: unknown RIS type UNKNOWN"));

    let article = &got.refs[0];
    assert_eq!(article.id, "bahloul2024automatic");
    assert_eq!(article.kind, "article");
    assert_eq!(article.year, 2024);
    assert_eq!(article.doi.as_deref(), Some("10.48084/etasr.7669"));
    assert_eq!(
        article.url.as_deref(),
        Some("https://doi.org/10.48084/etasr.7669")
    );
    assert_eq!(
        article.authors,
        ["Bahloul, Elhachemi", "Guerraiche, Khelifa"]
    );
    assert_eq!(article.topics, ["toolpath"]);

    let book = &got.refs[1];
    assert_eq!(book.kind, "book");
    assert_eq!(book.isbn.as_deref(), Some("978-0-201-89683-1"));
    assert_eq!(book.edition.as_deref(), Some("3"));
}

#[test]
fn ris_import_then_csl_export_and_import_roundtrip() {
    let original = import_ris(RIS).expect("RIS parses").refs;
    let csl = export_csl(&original).expect("CSL-JSON exports");
    let again = import_csl(&csl).expect("CSL-JSON parses");
    assert!(again.skipped.is_empty(), "{:?}", again.skipped);
    assert_eq!(again.refs, original);
}

#[test]
fn csl_imports_items_and_accepts_one_object() {
    let got = import_csl(CSL).expect("CSL parses");
    assert_eq!(got.refs.len(), 2);
    assert_eq!(got.refs[0].id, "bahloul2024automatic");
    assert_eq!(got.refs[0].kind, "article");
    assert_eq!(got.refs[0].doi.as_deref(), Some("10.48084/etasr.7669"));
    assert_eq!(got.refs[1].authors, ["Example, C."]);
    assert_eq!(got.refs[1].kind, "preprint");
    assert_eq!(got.refs[1].arxiv.as_deref(), Some("2401.00001"));
    assert_eq!(got.refs[1].publisher, "arXiv");

    let got = import_csl(CSL_ONE).expect("one item parses");
    assert_eq!(got.refs.len(), 1);
}

#[test]
fn published_refs_survive_csl_export_then_import() {
    let published = parse_jsonl(PUBLISHED).expect("published data parses");
    assert!(published.len() >= 100);
    let csl = export_csl(&published).expect("CSL-JSON exports");
    let again = import_csl(&csl).expect("CSL-JSON parses");
    assert!(again.skipped.is_empty(), "{:?}", again.skipped);
    assert_eq!(again.refs.len(), published.len());
    for (before, after) in published.iter().zip(&again.refs) {
        let mut expected = before.clone();
        expected.used_by.clear();
        assert_eq!(*after, expected, "{}", before.id);
    }
}

#[test]
fn csl_types_and_identifiers_are_the_public_form() {
    let record: Ref = serde_json::from_str(
        r#"{"id":"example2024note","authors":["Example, C."],"title":"A Note","year":2024,"type":"article","doi":"10.1234/abc","publisher":"Example Press","url":"https://doi.org/10.1234/abc","topics":[],"used_by":[]}"#,
    )
    .expect("record parses");
    let csl = export_csl(std::slice::from_ref(&record)).expect("exports");
    assert!(csl.contains("\"type\": \"article-journal\""), "{csl}");
    assert!(csl.contains("\"DOI\": \"10.1234/abc\""), "{csl}");
    assert!(
        csl.contains("\"container-title\": \"Example Press\""),
        "{csl}"
    );
}

#[test]
fn literal_authors_survive_csl_export_then_import() {
    let csl = r#"[
  {
    "type": "report",
    "title": "A Guide From An Organisation",
    "author": [{"literal": "NIST"}, {"family": "Smith", "given": "J."}],
    "issued": {"date-parts": [[2020]]},
    "DOI": "10.1234/org",
    "publisher": "NIST"
  }
] "#;
    let original = import_csl(csl).expect("CSL parses").refs;
    assert_eq!(original[0].authors, ["NIST", "Smith, J."]);
    let exported = export_csl(&original).expect("CSL-JSON exports");
    let again = import_csl(&exported).expect("CSL-JSON parses");
    assert!(again.skipped.is_empty(), "{:?}", again.skipped);
    assert_eq!(again.refs, original);
}

#[test]
fn csl_checks_the_isbn_like_ris_does() {
    let bad = r#"[{"type":"book","title":"A Book","issued":"2020","ISBN":"not-an-isbn","publisher":"P"}]"#;
    let got = import_csl(bad).expect("CSL parses");
    assert!(got.refs.is_empty());
    assert!(got.skipped[0].starts_with("item 1: no public citation"));

    let good = r#"[{"type":"book","title":"A Book","issued":"2020","ISBN":"978-0-201-89683-1","publisher":"P"}]"#;
    let got = import_csl(good).expect("CSL parses");
    assert_eq!(got.refs.len(), 1);
    assert_eq!(got.refs[0].isbn.as_deref(), Some("978-0-201-89683-1"));
}

#[test]
fn ris_checks_an_sn_with_the_isbn_rules() {
    let ris = "TY  - BOOK
AU  - Nobody, C.
T1  - A Book with a Bad Serial
PY  - 2020
SN  - not-an-isbn
PB  - Nobody
ER  - 
";
    let got = import_ris(ris).expect("RIS parses");
    assert!(got.refs.is_empty());
    assert!(got.skipped[0].starts_with("record 1: no public citation"));
}

#[test]
fn a_leading_bom_is_ignored_by_both_readers() {
    let ris = import_ris(&format!("\u{feff}{RIS}")).expect("RIS with a BOM parses");
    assert_eq!(ris.refs.len(), 2);
    assert_eq!(ris.skipped.len(), 2);
    let csl = import_csl(&format!("\u{feff}{CSL}")).expect("CSL-JSON with a BOM parses");
    assert_eq!(csl.refs.len(), 2);
    assert!(csl.skipped.is_empty(), "{:?}", csl.skipped);
}

#[test]
fn string_date_parts_and_raw_dates_give_the_year() {
    let csl = r#"[
  {"type":"report","title":"A String Date","issued":{"date-parts":[["2020"]]},"DOI":"10.1234/str","publisher":"P"},
  {"type":"report","title":"A Raw Date","issued":{"raw":"March 2021"},"DOI":"10.1234/raw","publisher":"P"}
] "#;
    let got = import_csl(csl).expect("CSL parses");
    assert_eq!(got.refs.len(), 2);
    assert_eq!(got.refs[0].year, 2020);
    assert_eq!(got.refs[1].year, 2021);
}

#[test]
fn an_unknown_csl_type_round_trips_as_misc() {
    let csl = r#"[{"type":"dataset","title":"A Dataset","issued":"2020","DOI":"10.1234/data","publisher":"P"}]"#;
    let got = import_csl(csl).expect("CSL parses");
    assert_eq!(got.refs[0].kind, "misc");
    let exported = export_csl(&got.refs).expect("CSL-JSON exports");
    assert!(exported.contains("\"type\": \"misc\""), "{exported}");
    let again = import_csl(&exported).expect("CSL-JSON parses");
    assert_eq!(again.refs, got.refs);
}

#[test]
fn doi_prefixes_are_stripped_in_every_reader() {
    let ris = "TY  - JOUR
AU  - Somebody, B.
T1  - A DOI With The Old Prefix
PY  - 2020
DO  - http://dx.doi.org/10.1234/old
PB  - Somebody
ER  - 
";
    let got = import_ris(ris).expect("RIS parses");
    assert_eq!(got.refs[0].doi.as_deref(), Some("10.1234/old"));
    let csl = r#"[{"type":"article-journal","title":"A DOI With The Old Prefix","issued":"2020","DOI":"http://dx.doi.org/10.1234/old","publisher":"P"}]"#;
    let got = import_csl(csl).expect("CSL parses");
    assert_eq!(got.refs[0].doi.as_deref(), Some("10.1234/old"));
}

#[test]
fn broken_formats_are_errors() {
    assert!(import_ris("TY  - JOUR\nT1  - No end\n").is_err());
    assert!(import_csl("{\"type\":").is_err());
    assert!(import_csl("42").is_err());
}
