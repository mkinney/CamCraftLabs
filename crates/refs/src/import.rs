// BibTeX entries to reference records (docs/refs.md): metadata only; the URL is only the DOI or arXiv landing page.
use crate::bibtex::{self, Entry};
use crate::record::Ref;

/// The result of an import: the records, and one message for each entry that was left out.
#[derive(Debug, Default)]
pub struct Imported {
    pub refs: Vec<Ref>,
    pub skipped: Vec<String>,
}

/// Import BibTeX text. An entry without a DOI, arXiv id or ISBN, a title, a year or a publisher is skipped with a reason.
pub fn import_bib(text: &str) -> Result<Imported, String> {
    let mut out = Imported::default();
    for e in bibtex::parse(text)? {
        match entry_to_ref(&e) {
            Ok(r) => out.refs.push(r),
            Err(why) => out.skipped.push(format!("{}: {why}", e.key)),
        }
    }
    Ok(out)
}

fn field(e: &Entry, name: &str) -> Option<String> {
    e.fields
        .get(name)
        .map(|v| bibtex::clean(v))
        .filter(|v| !v.is_empty())
}

fn entry_to_ref(e: &Entry) -> Result<Ref, String> {
    let title = field(e, "title").ok_or("no title")?;
    let year = field(e, "year")
        .or_else(|| field(e, "date"))
        .and_then(|y| y.chars().take(4).collect::<String>().parse::<u32>().ok())
        .ok_or("no year")?;
    let doi = field(e, "doi").map(|d| {
        strip_prefix(
            &d,
            &[
                "https://doi.org/",
                "http://doi.org/",
                "https://dx.doi.org/",
                "http://dx.doi.org/",
                "doi:",
            ],
        )
    });
    let arxiv = arxiv_id(e, doi.as_deref());
    let isbn = field(e, "isbn");
    if doi.is_none() && arxiv.is_none() && isbn.is_none() {
        return Err("no public citation (needs a DOI, arXiv id or ISBN)".into());
    }
    let authors: Vec<String> = e
        .fields
        .get("author")
        .map(|a| split_authors(a))
        .unwrap_or_default();
    let publisher = field(e, "publisher")
        .or_else(|| field(e, "journal"))
        .or_else(|| field(e, "journaltitle"))
        .or_else(|| field(e, "institution"))
        .or_else(|| field(e, "school"))
        .or_else(|| field(e, "booktitle"))
        .or_else(|| arxiv.as_ref().map(|_| "arXiv".to_string()))
        .ok_or("no publisher, journal or institution")?;
    let url = match (&doi, &arxiv) {
        (Some(d), _) => Some(format!("https://doi.org/{d}")),
        (None, Some(a)) => Some(format!("https://arxiv.org/abs/{a}")),
        _ => None,
    };
    let id = if !e.key.is_empty()
        && e.key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    {
        e.key.clone()
    } else {
        derive_id(&authors, year, &title)
    };
    Ok(Ref {
        id,
        authors,
        title,
        year,
        kind: kind_of(
            &e.kind,
            arxiv.is_some() || field(e, "pubstate").as_deref() == Some("prepublished"),
            doi.is_some() && !matches!(e.kind.as_str(), "misc" | "unpublished"),
        ),
        doi,
        arxiv,
        isbn,
        edition: field(e, "edition"),
        publisher,
        url,
        topics: Vec::new(),
        used_by: Vec::new(),
    })
}

pub(crate) fn strip_prefix(s: &str, prefixes: &[&str]) -> String {
    for p in prefixes {
        if s.get(..p.len()).is_some_and(|h| h.eq_ignore_ascii_case(p)) {
            return s[p.len()..].to_string();
        }
    }
    s.to_string()
}

/// The arXiv id from `eprint` (when the archive prefix says arXiv, or there is none and the id looks like one) or `arxiv`.
fn arxiv_id(e: &Entry, doi: Option<&str>) -> Option<String> {
    let prefix = field(e, "archiveprefix")
        .or_else(|| field(e, "eprinttype"))
        .map(|p| p.to_lowercase());
    if let Some(a) = field(e, "arxiv") {
        return Some(strip_prefix(&a, &["arxiv:", "https://arxiv.org/abs/"]));
    }
    let eprint = field(e, "eprint")?;
    match prefix.as_deref() {
        Some("arxiv") => Some(strip_prefix(&eprint, &["arxiv:"])),
        None if doi.is_none() && eprint.contains('.') => Some(strip_prefix(&eprint, &["arxiv:"])),
        _ => None,
    }
}

fn kind_of(bib: &str, preprint: bool, has_doi: bool) -> String {
    match bib {
        "article" if !preprint || has_doi => "article",
        "techreport" => "report",
        "book" | "inbook" | "incollection" => "book",
        "inproceedings" | "conference" | "proceedings" => "proceedings",
        "phdthesis" | "mastersthesis" | "thesis" => "thesis",
        _ if preprint => "preprint",
        _ => "misc",
    }
    .to_string()
}

/// `Family, Given` for each name, from the raw `author` value: it is split at the word `and` outside braces, before
/// the braces are removed. `Given Family` is turned around; a name wholly in braces (a corporate author) or a single
/// word is kept as written.
fn split_authors(raw: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut cur = String::new();
    let mut word = String::new();
    let mut depth = 0i32;
    for ch in raw.chars().chain(std::iter::once(' ')) {
        if ch.is_whitespace() && depth <= 0 {
            if word == "and" {
                names.push(std::mem::take(&mut cur));
            } else if !word.is_empty() {
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.push_str(&word);
            }
            word.clear();
            continue;
        }
        match ch {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        word.push(ch);
    }
    names.push(cur);
    names
        .iter()
        .filter(|n| !n.is_empty())
        .map(|n| {
            let corporate = n.starts_with('{') && n.ends_with('}') && n.matches('{').count() == 1;
            let name = bibtex::clean(n);
            if corporate || name.contains(',') {
                return name;
            }
            match name.rsplit_once(' ') {
                Some((given, family)) => format!("{family}, {given}"),
                None => name,
            }
        })
        .collect()
}

/// The id rule of docs/refs.md: first author's family name, year, first word of the title; with no author, first title word, year, next title word.
pub(crate) fn derive_id(authors: &[String], year: u32, title: &str) -> String {
    let words: Vec<String> = title
        .split_whitespace()
        .map(alnum)
        .filter(|w| !w.is_empty())
        .collect();
    let word = |i: usize| words.get(i).cloned().unwrap_or_default();
    match authors.first() {
        Some(a) => format!(
            "{}{year}{}",
            alnum(a.split(',').next().unwrap_or("")),
            word(0)
        ),
        None => format!("{}{year}{}", word(0), word(1)),
    }
}

fn alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}
