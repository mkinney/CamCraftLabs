// Merge of reference sets by key (DOI, else arXiv id, else ISBN); keeps all claims and flags disagreements. Our own rule (CamCraftLabs#20).
use crate::record::Ref;
use std::collections::HashMap;

/// A field on which two records with the same key disagree.
#[derive(Debug, PartialEq)]
pub struct Disagreement {
    pub key: String,
    pub field: &'static str,
    pub left: String,
    pub right: String,
}

/// The merged records, and the disagreements that were found.
#[derive(Debug, Default)]
pub struct Merged {
    pub refs: Vec<Ref>,
    pub disagreements: Vec<Disagreement>,
    /// Ids of records that have no DOI, arXiv id or ISBN; they are kept and never merged.
    pub keyless: Vec<String>,
}

/// Merge `sets` in order. Records with the same key and the same claims become one (topics and `used_by` are joined).
/// When the title, the year, the family names of the authors, the type or the publisher differ, or when both records
/// have an arXiv id, ISBN or edition and these differ, both records are kept and the difference is reported. A missing
/// arXiv id, ISBN or edition is filled in from the later record. `url` is derived from the key and is not compared.
pub fn merge(sets: &[Vec<Ref>]) -> Merged {
    let mut m = Merged::default();
    let mut first: HashMap<String, usize> = HashMap::new();
    for r in sets.iter().flatten() {
        let Some(key) = r.key() else {
            m.keyless.push(r.id.clone());
            m.refs.push(r.clone());
            continue;
        };
        let Some(&at) = first.get(&key) else {
            first.insert(key, m.refs.len());
            m.refs.push(r.clone());
            continue;
        };
        let diffs = compare(&key, &m.refs[at], r);
        if diffs.is_empty() {
            let kept = &mut m.refs[at];
            join(&mut kept.topics, &r.topics);
            join(&mut kept.used_by, &r.used_by);
            if kept.isbn.is_none() {
                kept.isbn.clone_from(&r.isbn);
            }
            if kept.arxiv.is_none() {
                kept.arxiv.clone_from(&r.arxiv);
            }
            if kept.edition.is_none() {
                kept.edition.clone_from(&r.edition);
            }
        } else {
            m.disagreements.extend(diffs);
            m.refs.push(r.clone());
        }
    }
    m
}

fn join(into: &mut Vec<String>, from: &[String]) {
    for v in from {
        if !into.contains(v) {
            into.push(v.clone());
        }
    }
}

fn compare(key: &str, a: &Ref, b: &Ref) -> Vec<Disagreement> {
    let mut d = Vec::new();
    let mut check = |field: &'static str, l: String, r: String, same: bool| {
        if !same {
            d.push(Disagreement {
                key: key.to_string(),
                field,
                left: l,
                right: r,
            });
        }
    };
    check(
        "title",
        a.title.clone(),
        b.title.clone(),
        norm(&a.title) == norm(&b.title),
    );
    check(
        "year",
        a.year.to_string(),
        b.year.to_string(),
        a.year == b.year,
    );
    let (fa, fb) = (families(a), families(b));
    check("authors", fa.join("; "), fb.join("; "), fa == fb);
    check("type", a.kind.clone(), b.kind.clone(), a.kind == b.kind);
    check(
        "publisher",
        a.publisher.clone(),
        b.publisher.clone(),
        norm(&a.publisher) == norm(&b.publisher),
    );
    // The identifiers and the edition are compared only when both records have a value; a missing one is filled in.
    let mut both = |field: &'static str, x: &Option<String>, y: &Option<String>| {
        if let (Some(x), Some(y)) = (x, y) {
            check(field, x.clone(), y.clone(), norm(x) == norm(y));
        }
    };
    both("arxiv", &a.arxiv, &b.arxiv);
    both("isbn", &a.isbn, &b.isbn);
    both("edition", &a.edition, &b.edition);
    d
}

/// A title for comparison: letters and digits only, lower case.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The family names of the authors, normalised. Order counts; a record with no authors is compared as empty.
fn families(r: &Ref) -> Vec<String> {
    r.authors
        .iter()
        .map(|a| norm(a.split(',').next().unwrap_or(a)))
        .collect()
}
