// Tests that pin the fixes of the review of PR 77: non-ASCII DOI, stray '@', books, verbatim fields, braces, merge claims.
use refs::{export_bib, import_bib, merge, parse_jsonl};

const BOOKS: &str = include_str!("data/books.bib");
const PUBLISHED: &str = include_str!("../../../data/refs/refs.jsonl");

fn first() -> refs::Ref {
    parse_jsonl(PUBLISHED).expect("parses").remove(0)
}

#[test]
fn imports_books_proceedings_and_theses_and_roundtrips_them() {
    let got = import_bib(BOOKS).expect("books parse; an @ in a comment is skipped");
    assert!(got.skipped.is_empty(), "{:?}", got.skipped);
    let kinds: Vec<_> = got.refs.iter().map(|r| r.kind.as_str()).collect();
    assert_eq!(kinds, ["book", "proceedings", "thesis"]);
    let book = &got.refs[0];
    assert_eq!(book.isbn.as_deref(), Some("978-0-201-89683-1"));
    assert_eq!(book.edition.as_deref(), Some("3"));
    assert_eq!(book.authors, ["Knuth, Donald E."]);
    assert_eq!(got.refs[2].publisher, "Some University");
    assert_eq!(
        got.refs[2].authors,
        ["Society of Manufacturing Engineers", "Roe, Richard"],
        "a name in braces is kept whole"
    );
    let bib = export_bib(&got.refs);
    assert!(bib.contains("@book{knuth1997"), "{bib}");
    assert!(bib.contains("isbn = {978-0-201-89683-1}"), "{bib}");
    assert!(bib.contains("edition = {3}"), "{bib}");
    assert!(bib.contains("@inproceedings{conf2019"), "{bib}");
    assert!(bib.contains("@phdthesis{thesis2018"), "{bib}");
    let again = import_bib(&bib).expect("exported BibTeX parses");
    assert_eq!(again.refs, got.refs);
}

#[test]
fn a_non_ascii_doi_is_data_not_a_panic() {
    let got = import_bib("@article{k, title={T}, year={2020}, journal={J}, doi={abcé/x}}")
        .expect("parses");
    assert_eq!(got.refs[0].doi.as_deref(), Some("abcé/x"));
}

#[test]
fn an_at_sign_outside_an_entry_is_ignored() {
    let text = "% contact someone@example.org\n@article{k, title={T}, year={2020}, journal={J}, doi={10.1/x}}";
    let got = import_bib(text).expect("parses");
    assert_eq!(got.refs.len(), 1);
}

#[test]
fn doi_and_url_are_written_verbatim() {
    let mut r = first();
    r.doi = Some("10.1/a_b%c".into());
    r.url = Some("https://doi.org/10.1/a_b%c".into());
    let bib = export_bib(std::slice::from_ref(&r));
    assert!(bib.contains("doi = {10.1/a_b%c}"), "{bib}");
    assert!(bib.contains("url = {https://doi.org/10.1/a_b%c}"), "{bib}");
    assert_eq!(import_bib(&bib).expect("parses").refs[0].doi, r.doi);
}

#[test]
fn a_title_with_unbalanced_braces_survives_export_then_import() {
    let mut r = first();
    r.title = "Set {x} and }".into();
    let again = import_bib(&export_bib(std::slice::from_ref(&r))).expect("parses");
    assert_eq!(again.refs.len(), 1, "{:?}", again.skipped);
    assert_eq!(again.refs[0].title, "Set {x} and }");
}

#[test]
fn merge_flags_publisher_and_identifier_differences_and_fills_gaps() {
    let mut a = first();
    a.doi = Some("10.1/merge-test".into());
    a.arxiv = None;
    a.publisher = "Pub A".into();
    let mut b = a.clone();
    b.publisher = "Pub B".into();
    b.arxiv = Some("2001.00001".into());
    let m = merge(&[vec![a.clone()], vec![b.clone()]]);
    let fields: Vec<_> = m.disagreements.iter().map(|d| d.field).collect();
    assert_eq!(fields, ["publisher"]);
    assert_eq!(m.refs.len(), 2, "both claims are kept");
    b.publisher = "Pub A".into();
    let m = merge(&[vec![a.clone()], vec![b]]);
    assert!(m.disagreements.is_empty());
    assert_eq!(m.refs.len(), 1);
    assert_eq!(
        m.refs[0].arxiv.as_deref(),
        Some("2001.00001"),
        "a gap is filled"
    );
    let mut c = a.clone();
    c.isbn = Some("978-0-12".into());
    let mut d = a;
    d.isbn = Some("978-0-13".into());
    let m = merge(&[vec![c], vec![d]]);
    assert_eq!(m.disagreements[0].field, "isbn");
}

#[test]
fn key_uses_arxiv_when_there_is_no_doi() {
    let mut r = first();
    r.doi = None;
    r.isbn = Some("978-0-12".into());
    r.arxiv = Some("2001.00001".into());
    assert_eq!(r.key().as_deref(), Some("arxiv:2001.00001"));
}
