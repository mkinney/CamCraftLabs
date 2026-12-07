//! Keeps the sources in the formula-check findings equal to the formula records
//! (data/formulas/formulas.jsonl). Provenance: CamCraftLabs#20 and #34.

use formulas::IMPLEMENTED;
use formulas::check::{AGREE, Comparison, LABELS, finding};
use serde_json::Value;
use std::path::PathBuf;

fn records() -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/formulas/formulas.jsonl");
    let text = std::fs::read_to_string(&path).expect("formulas.jsonl");
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("json line"))
        .collect()
}

#[test]
fn every_check_source_matches_its_formula_record() {
    let recs = records();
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
        let doc = f.why.source.document.expect("document");
        let src = &rec["source"];
        let pdf_page = src["pdf_page"].as_str().expect("pdf_page");
        match f.why.source.page {
            Some(p) => assert!(
                p.to_string() == pdf_page
                    || src["citation"]
                        .as_str()
                        .is_some_and(|c| c.contains(&format!("pdf page {p}"))),
                "{label}: page {p} is not in the record"
            ),
            // A range or a ref id: the document text names the page or the ref.
            None => assert!(
                doc.contains(&format!("p.{pdf_page}"))
                    || src["ref"].as_str().is_some_and(|r| doc.contains(r)),
                "{label}: source does not name page {pdf_page}"
            ),
        }
        // The author named in the citation is the author in the finding.
        if let Some(c) = src["citation"].as_str() {
            // A record may cite two works (`; `): the finding names one of them.
            let authors: Vec<&str> = c.split("; ").filter_map(|p| p.split(',').next()).collect();
            assert!(
                authors.iter().any(|a| doc.contains(a)),
                "{label}: none of {authors:?} in `{doc}`"
            );
        }
    }
}
