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

/// The works of a record's citation (`; ` separates two works): the author before the first
/// comma, and the page of that work (`pdf page N` in the work, else the record's `pdf_page`).
fn works(src: &Value) -> Vec<(String, String)> {
    let pdf_page = src["pdf_page"].as_str().expect("pdf_page");
    let Some(c) = src["citation"].as_str() else {
        return Vec::new();
    };
    c.split("; ")
        .map(|w| {
            let author = w.split(',').next().expect("author").to_string();
            let page = w
                .split("pdf page ")
                .nth(1)
                .map_or(pdf_page.to_string(), |r| {
                    r.chars().take_while(char::is_ascii_digit).collect()
                });
            (author, page)
        })
        .collect()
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
            assert_eq!(page_text, pdf_page, "{label}: page is not in the record");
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
