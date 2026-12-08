// The audit of a refs JSONL file: clean room, private data, a public citation for each record
// and copied text, the same checks the ncfacts audit makes of a fact file (CamCraftLabs#20);
// the patterns are ours, from the AGENTS.md rules and docs/refs.md. No code copied.

use std::collections::HashSet;

use crate::auditchecks::{cleanroom_reasons, private_reasons};
use crate::record::Ref;

/// One thing the audit found: the line, the check, the field and the reason.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub line: usize,
    pub check: &'static str,
    pub field: String,
    pub detail: String,
}

/// Audit one refs JSONL file: every finding, and the number of records read.
pub fn audit_text(text: &str) -> (Vec<Finding>, usize) {
    let mut findings = Vec::new();
    let mut ids: HashSet<String> = HashSet::new();
    let mut records = 0;
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        records += 1;
        let n = n + 1;
        // clean room and private data over the raw line, so a broken record is checked too
        findings.extend(raw_findings(n, line));
        match serde_json::from_str::<Ref>(line) {
            Err(e) => findings.push(Finding {
                line: n,
                check: "format",
                field: "(line)".into(),
                detail: format!("the record does not parse as a reference: {e}"),
            }),
            Ok(r) => {
                if r.id.is_empty() {
                    findings.push(Finding {
                        line: n,
                        check: "format",
                        field: "id".into(),
                        detail: "the record has no id".into(),
                    });
                } else if !ids.insert(r.id.clone()) {
                    findings.push(Finding {
                        line: n,
                        check: "format",
                        field: "id".into(),
                        detail: format!("duplicate id {}", r.id),
                    });
                }
                findings.extend(citation_findings(n, &r));
                findings.extend(wording_findings(n, &r));
            }
        }
    }
    (findings, records)
}

fn raw_findings(n: usize, line: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for why in cleanroom_reasons(line) {
        out.push(Finding {
            line: n,
            check: "cleanroom",
            field: "(line)".into(),
            detail: why.to_string(),
        });
    }
    for why in private_reasons(line) {
        out.push(Finding {
            line: n,
            check: "private",
            field: "(line)".into(),
            detail: why,
        });
    }
    out
}

/// A record must carry a public citation, and a URL only as the landing page of its key.
fn citation_findings(n: usize, r: &Ref) -> Vec<Finding> {
    let mut out = Vec::new();
    if r.doi.is_none() && r.arxiv.is_none() && r.isbn.is_none() {
        out.push(Finding {
            line: n,
            check: "citation",
            field: "doi".into(),
            detail: "the record has no DOI, arXiv id or ISBN".into(),
        });
    }
    if let Some(url) = &r.url {
        let expected = match (&r.doi, &r.arxiv) {
            (Some(d), _) => Some(format!("https://doi.org/{d}")),
            (None, Some(a)) => Some(format!("https://arxiv.org/abs/{a}")),
            _ => None,
        };
        match expected {
            Some(want) if want != *url => out.push(Finding {
                line: n,
                check: "citation",
                field: "url".into(),
                detail: format!("the url must be the landing page of the key: {want}"),
            }),
            None if !url.starts_with("https://") => out.push(Finding {
                line: n,
                check: "citation",
                field: "url".into(),
                detail: "a url without a DOI or arXiv key must be an https page".into(),
            }),
            _ => {}
        }
    }
    out
}

/// Document text does not belong in a citation record. The title is the one field written as
/// the document's own (a citation), and identifiers, landing pages and file paths are kept out
/// of the count because their syntax, not prose, makes them long; journal names run long too,
/// so `publisher` gets a wider bound than the other metadata fields.
fn wording_findings(n: usize, r: &Ref) -> Vec<Finding> {
    let mut out = Vec::new();
    let check = |field: &str, value: &str, bound: usize, out: &mut Vec<Finding>| {
        let words = word_count(value);
        if words >= bound {
            out.push(Finding {
                line: n,
                check: "wording",
                field: field.to_string(),
                detail: format!(
                    "{words} words in a row: a citation record holds metadata, not document text"
                ),
            });
        }
    };
    check("id", &r.id, 8, &mut out);
    for (i, a) in r.authors.iter().enumerate() {
        check(&format!("authors[{i}]"), a, 8, &mut out);
    }
    check("publisher", &r.publisher, 12, &mut out);
    if let Some(e) = &r.edition {
        check("edition", e, 8, &mut out);
    }
    for (i, t) in r.topics.iter().enumerate() {
        check(&format!("topics[{i}]"), t, 8, &mut out);
    }
    out
}

/// Whole words in any script: runs of letters and digits.
fn word_count(text: &str) -> usize {
    let mut n = 0;
    let mut in_word = false;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if !in_word {
                n += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }
    n
}
