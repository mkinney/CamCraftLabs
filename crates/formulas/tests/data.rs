//! Checks the shape of data/formulas/formulas.jsonl and data/refs/refs.jsonl: required fields,
//! links between them, public URLs only, and no private paths or library flags.
//! Provenance: the inclusion rules in docs/refs.md (CamCraftLabs#20).

use serde_json::Value;
use std::collections::HashSet;
use std::path::PathBuf;

fn read_jsonl(rel: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(i, l)| serde_json::from_str(l).unwrap_or_else(|e| panic!("{rel}:{}: {e}", i + 1)))
        .collect()
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

#[test]
fn refs_have_required_fields_and_public_urls() {
    let refs = read_jsonl("data/refs/refs.jsonl");
    assert!(!refs.is_empty());
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    for r in &refs {
        let id = s(r, "id");
        assert!(
            !id.is_empty() && ids.insert(id.to_string()),
            "duplicate or empty id {id}"
        );
        assert!(!s(r, "title").is_empty(), "{id}: title");
        assert!(
            r.get("year").and_then(Value::as_u64).is_some(),
            "{id}: year"
        );
        assert!(
            r.get("authors").is_some_and(Value::is_array),
            "{id}: authors"
        );
        assert!(r.get("topics").is_some_and(Value::is_array), "{id}: topics");
        let (doi, arxiv, url) = (s(r, "doi"), s(r, "arxiv"), s(r, "url"));
        assert!(
            !doi.is_empty() || !arxiv.is_empty(),
            "{id}: needs a DOI or an arXiv id"
        );
        assert!(
            keys.insert(if doi.is_empty() { arxiv } else { doi }.to_string()),
            "{id}: duplicate key"
        );
        let expected = if doi.is_empty() {
            format!("https://arxiv.org/abs/{arxiv}")
        } else {
            format!("https://doi.org/{doi}")
        };
        assert_eq!(
            url, expected,
            "{id}: url must be the DOI or arXiv landing page"
        );
        for u in r
            .get("used_by")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            assert!(
                u.as_str().is_some_and(|p| p.starts_with("crates/")),
                "{id}: used_by {u}"
            );
        }
        for banned in ["collection", "publishable", "path", "sha", "open_access"] {
            assert!(
                r.get(banned).is_none(),
                "{id}: field {banned} must not be published"
            );
        }
    }
}

#[test]
fn no_private_paths_in_data() {
    for rel in [
        "data/refs/refs.jsonl",
        "data/formulas/formulas.jsonl",
        "data/formulas/candidates.jsonl",
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel);
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for bad in ["/Users/", "/home/", "~/", "file://", "C:\\"] {
            assert!(!text.contains(bad), "{rel} contains {bad}");
        }
    }
}

/// A record that cites Smith (1993) or Fitzpatrick (3rd ed.) carries, for that book, the
/// edition, the volume, the printed page and the pdf page of the library copy, and its
/// citation says what the page shows (CamCraftLabs#190).
#[test]
fn smith_and_fitzpatrick_carry_edition_volume_and_printed_page() {
    let forms = read_jsonl("data/formulas/formulas.jsonl");
    let mut seen = Vec::new();
    for f in &forms {
        let id = s(f, "id");
        let src = &f["source"];
        let citation = s(src, "citation");
        for author in ["Smith", "Fitzpatrick"] {
            let Some(work) = citation
                .split("; ")
                .find(|w| w.split(',').next() == Some(author))
            else {
                continue;
            };
            seen.push(author);
            let book = src["books"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|b| s(b, "author") == author)
                .unwrap_or_else(|| panic!("{id}: no books entry for {author}"));
            for field in ["title", "edition", "volume", "page", "pdf_page", "shows"] {
                assert!(!s(book, field).is_empty(), "{id}: {author} has no {field}");
            }
            let (page, pdf_page, shows) = (s(book, "page"), s(book, "pdf_page"), s(book, "shows"));
            assert!(
                work.contains(&format!("p. {page} (pdf page {pdf_page}): {shows}")),
                "{id}: the citation of {author} must give p. {page}, the pdf page and what the page shows: {work}"
            );
            assert!(work.contains(s(book, "title")), "{id}: {author} title");
        }
    }
    seen.sort_unstable();
    assert_eq!(seen, ["Fitzpatrick", "Smith"], "both books are cited");
}

#[test]
fn formulas_match_the_crate_and_cite_a_source() {
    let refs: HashSet<String> = read_jsonl("data/refs/refs.jsonl")
        .iter()
        .map(|r| s(r, "id").to_string())
        .collect();
    let forms = read_jsonl("data/formulas/formulas.jsonl");
    let ids: Vec<&str> = forms.iter().map(|f| s(f, "id")).collect();
    assert_eq!(ids, formulas::IMPLEMENTED);
    for f in &forms {
        let id = s(f, "id");
        assert!(
            !s(f, "relation").is_empty() && !s(f, "valid").is_empty(),
            "{id}"
        );
        let vars = f
            .get("variables")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        assert!(
            !vars.is_empty() && vars.iter().all(|v| !s(v, "unit").is_empty()),
            "{id}: units"
        );
        let src = f.get("source").cloned().unwrap_or(Value::Null);
        assert!(!s(&src, "pdf_page").is_empty(), "{id}: page");
        match src.get("open_access").and_then(Value::as_bool) {
            Some(true) => assert!(refs.contains(s(&src, "ref")), "{id}: ref not in refs.jsonl"),
            Some(false) => {
                assert!(
                    src.get("ref").is_some_and(Value::is_null),
                    "{id}: closed source has no ref"
                );
                assert!(
                    !s(&src, "citation").is_empty() && s(&src, "note").contains("not open access")
                );
            }
            None => panic!("{id}: open_access must be set"),
        }
    }
}
