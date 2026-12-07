// Tests for import, export and merge of references; the roundtrip runs over the published data/refs/refs.jsonl.
use refs::{export_bib, import_bib, merge, parse_jsonl};

const SAMPLE: &str = include_str!("data/sample.bib");
const PUBLISHED: &str = include_str!("../../../data/refs/refs.jsonl");

#[test]
fn imports_bibtex_into_refs() {
    let got = import_bib(SAMPLE).expect("sample parses");
    assert_eq!(got.refs.len(), 2);
    let a = &got.refs[0];
    assert_eq!(
        a.id, "bahloul2024automatic",
        "a cite key with capitals gets the derived id"
    );
    assert_eq!(
        a.doi.as_deref(),
        Some("10.48084/etasr.7669"),
        "the doi.org prefix is removed"
    );
    assert_eq!(
        a.url.as_deref(),
        Some("https://doi.org/10.48084/etasr.7669")
    );
    assert_eq!(
        a.title,
        "Automatic Call of CPO Toolpaths without Uncut Regions for 2.5 D Pocket Milling"
    );
    assert_eq!(a.authors, ["Bahloul, Elhachemi", "Guerraiche, Khelifa"]);
    assert_eq!(a.kind, "article");
    assert_eq!(
        a.publisher, "Engineering, Technology & Applied Science Research",
        "an @string macro is expanded"
    );
    let b = &got.refs[1];
    assert_eq!(b.arxiv.as_deref(), Some("1412.5034"));
    assert_eq!(b.kind, "preprint");
    assert_eq!(
        b.authors,
        ["Abrahamsen, Mikkel"],
        "Given Family is turned around"
    );
    assert_eq!(b.publisher, "arXiv");
    assert_eq!(b.url.as_deref(), Some("https://arxiv.org/abs/1412.5034"));
}

#[test]
fn skips_an_entry_with_no_public_identifier() {
    let got = import_bib(SAMPLE).expect("sample parses");
    assert_eq!(got.skipped.len(), 1);
    assert!(
        got.skipped[0].starts_with("nodoi2000: no public citation"),
        "{:?}",
        got.skipped
    );
}

#[test]
fn reports_a_broken_file() {
    assert!(import_bib("@article{k, title = {open").is_err());
    assert!(import_bib("@article{k, title}").is_err());
}

#[test]
fn published_refs_survive_export_then_import() {
    let published = parse_jsonl(PUBLISHED).expect("published data parses");
    assert!(published.len() >= 100);
    let again = import_bib(&export_bib(&published)).expect("exported BibTeX parses");
    assert!(again.skipped.is_empty(), "{:?}", again.skipped);
    assert_eq!(again.refs.len(), published.len());
    for (p, q) in published.iter().zip(&again.refs) {
        assert_eq!(p.id, q.id);
        assert_eq!(p.authors, q.authors, "{}", p.id);
        assert_eq!(
            (&p.title, p.year, &p.kind),
            (&q.title, q.year, &q.kind),
            "{}",
            p.id
        );
        assert_eq!(
            (&p.doi, &p.arxiv, &p.publisher, &p.url),
            (&q.doi, &q.arxiv, &q.publisher, &q.url),
            "{}",
            p.id
        );
    }
}

#[test]
fn merge_joins_agreeing_records_and_keeps_every_claim() {
    let published = parse_jsonl(PUBLISHED).expect("published data parses");
    let mut other = published[..3].to_vec();
    other[0].topics.push("from-other-set".into());
    other[1].title = other[1].title.to_uppercase(); // same title, other capitals: not a disagreement
    let m = merge(&[published.clone(), other]);
    assert_eq!(m.refs.len(), published.len());
    assert!(m.disagreements.is_empty(), "{:?}", m.disagreements);
    assert!(m.refs[0].topics.contains(&"from-other-set".to_string()));
}

#[test]
fn merge_flags_a_disagreement_and_keeps_both() {
    let published = parse_jsonl(PUBLISHED).expect("published data parses");
    let mut other = published[..2].to_vec();
    other[0].year += 1;
    other[1].authors = vec!["Else, Someone".into()];
    let m = merge(&[published.clone(), other]);
    assert_eq!(m.refs.len(), published.len() + 2, "both claims are kept");
    let fields: Vec<_> = m.disagreements.iter().map(|d| d.field).collect();
    assert_eq!(fields, ["year", "authors"]);
    assert_eq!(
        m.disagreements[0].key,
        published[0].key().expect("has a key")
    );
}

#[test]
fn key_prefers_doi_then_arxiv_then_isbn() {
    let mut r = parse_jsonl(PUBLISHED)
        .expect("published data parses")
        .remove(0);
    r.doi = Some("10.1/AbC".into());
    r.isbn = Some("978-0-12".into());
    assert_eq!(r.key().as_deref(), Some("doi:10.1/abc"));
    r.doi = None;
    r.arxiv = Some("2001.00001".into());
    assert_eq!(r.key().as_deref(), Some("arxiv:2001.00001"));
    r.arxiv = None;
    assert_eq!(r.key().as_deref(), Some("isbn:978012"));
}
