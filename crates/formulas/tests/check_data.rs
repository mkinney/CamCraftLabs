//! Keeps the sources in the formula-check findings equal to the formula records
//! (data/formulas/formulas.jsonl) and to the reference records (data/refs/refs.jsonl).
//! Provenance: CamCraftLabs#20 and #34.

use formulas::IMPLEMENTED;
use formulas::check::{AGREE, Comparison, LABELS, finding};
use serde_json::Value;
use std::path::PathBuf;

fn lines(rel: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    let text = std::fs::read_to_string(&path).expect("data file");
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("json line"))
        .collect()
}

/// What a finding's source says: document text and page.
fn source_of(label: &str) -> (String, Option<u32>) {
    let f = finding(
        &Comparison {
            label: label.into(),
            camcraft_fn: "x".into(),
            cases: 1,
            max_rel: 1.0,
            worst: "x".into(),
        },
        AGREE,
    )
    .expect("comparison")
    .expect("finding");
    (f.why.source.document.expect("document"), f.why.source.page)
}

/// The printed page of a work, written `p. N` (or `p. N-M`) in the citation (CamCraftLabs#190).
fn printed_page(work: &str) -> Option<String> {
    work.match_indices("p. ").find_map(|(i, key)| {
        let rest = &work[i + key.len()..];
        let starts_word = i == 0 || work[..i].ends_with(' ');
        let page: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '-')
            .collect();
        (starts_word && page.starts_with(|c: char| c.is_ascii_digit())).then_some(page)
    })
}

/// The works of a record's citation (`; ` separates two works): the author before the first
/// comma, and the page of that work: its printed page (`p. N`) when the citation gives one,
/// else `pdf page N` in the work, else the record's `pdf_page`.
fn works(src: &Value) -> Vec<(String, String)> {
    let pdf_page = src["pdf_page"].as_str().expect("pdf_page");
    let Some(c) = src["citation"].as_str() else {
        return Vec::new();
    };
    c.split("; ")
        .map(|w| {
            let author = w.split(',').next().expect("author").to_string();
            let page = printed_page(w).unwrap_or_else(|| {
                w.split("pdf page ")
                    .nth(1)
                    .map_or(pdf_page.to_string(), |r| {
                        r.chars().take_while(char::is_ascii_digit).collect()
                    })
            });
            (author, page)
        })
        .collect()
}

#[test]
fn a_printed_page_is_read_from_the_citation() {
    assert_eq!(
        printed_page("Smith, X, 1993, p. 295 (pdf page 305): y"),
        Some("295".into())
    );
    assert_eq!(
        printed_page("A, B, pp. 1-2, p. 56-58"),
        Some("56-58".into())
    );
    assert_eq!(printed_page("A, B, pdf page 305"), None);
    assert_eq!(printed_page("A, Group. 3"), None, "p. must start a word");
    let src: Value = serde_json::from_str(
        r#"{"pdf_page": "993", "citation": "Oberg, M (n); Fitzpatrick, M., T, p. 769 (pdf page 788): feed"}"#,
    )
    .expect("json");
    assert_eq!(
        works(&src),
        [
            ("Oberg".to_string(), "993".to_string()),
            ("Fitzpatrick".to_string(), "769".to_string())
        ]
    );
}

/// The text names exactly this page or range: `p.56-58` is not found in `p.56-580`.
fn names_page(doc: &str, page: &str) -> bool {
    let key = format!("p.{page}");
    doc.match_indices(&key)
        .any(|(i, _)| !doc[i + key.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

#[test]
fn a_page_range_in_the_text_must_match_exactly() {
    assert!(names_page("D pdf p.56-58", "56-58"));
    assert!(names_page("D pdf p.56-58, x", "56-58"));
    assert!(!names_page("D pdf p.56-580", "56-58"));
    assert!(!names_page("D pdf p.560", "56"));
    assert!(names_page("D pdf p.56", "56"));
}

#[test]
fn every_check_source_matches_its_formula_record() {
    let recs = lines("../../data/formulas/formulas.jsonl");
    let refs = lines("../../data/refs/refs.jsonl");
    for label in LABELS {
        let id = label.split(" (").next().expect("id");
        assert!(
            IMPLEMENTED.contains(&id),
            "{label}: not an implemented formula"
        );
        let rec = recs
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("{label}: no record"));
        let (doc, page) = source_of(label);
        let src = &rec["source"];
        let pdf_page = src["pdf_page"].as_str().expect("pdf_page");
        let works = works(src);

        // The page: always checked. One number is the `page` field; a range is in the text.
        // For a record with two works, the page must belong to the work that is named.
        let page_text = match page {
            Some(p) => p.to_string(),
            None => {
                assert!(
                    names_page(&doc, pdf_page),
                    "{label}: source does not name page {pdf_page}"
                );
                pdf_page.to_string()
            }
        };
        if works.len() > 1 {
            let (author, _) = works
                .iter()
                .find(|(_, p)| *p == page_text)
                .unwrap_or_else(|| panic!("{label}: page {page_text} is in no work of the record"));
            assert!(
                doc.contains(author.as_str()),
                "{label}: `{doc}` lacks {author}"
            );
            for (other, _) in works.iter().filter(|(a, _)| a != author) {
                assert!(
                    !doc.contains(other.as_str()),
                    "{label}: `{doc}` names the other work ({other})"
                );
            }
        } else {
            let record_page = works.first().map_or(pdf_page, |(_, p)| p.as_str());
            assert_eq!(page_text, record_page, "{label}: page is not in the record");
            for (author, _) in &works {
                assert!(
                    doc.contains(author.as_str()),
                    "{label}: `{doc}` lacks {author}"
                );
            }
        }

        // A record with a ref: the ref id and the surname of every author are in the text.
        if let Some(r) = src["ref"].as_str() {
            assert!(doc.contains(r), "{label}: ref {r} not in `{doc}`");
            let rr = refs
                .iter()
                .find(|x| x["id"] == r)
                .unwrap_or_else(|| panic!("{label}: ref {r} not in data/refs"));
            for a in rr["authors"].as_array().expect("authors") {
                let surname = a
                    .as_str()
                    .expect("author")
                    .split(',')
                    .next()
                    .expect("surname");
                assert!(
                    doc.contains(surname),
                    "{label}: author {surname} not in `{doc}`"
                );
            }
        }
    }
}
