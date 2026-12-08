// A folder of PDFs into `refs` records: title, authors, year, identifiers and publisher, taken
// from the document's own metadata (the XMP packet, the information dictionary) first; the
// identifiers are scanned in the metadata and in the text of the first and last pages, and the
// title falls back to the first plausible line of that page text; a year taken only from the
// file's own date is returned with a note; CamCraftLabs#20. Our own rules; docs/refs.md.

use std::path::Path;

use crate::identifiers::{find_arxiv, find_doi, find_isbn};
use crate::import::derive_id;
use crate::pdf::{Dict, Document, Obj};
use crate::pdftext::{clean_text, decode_text_bytes};
use crate::record::Ref;
use crate::xmp::{xmp_field, xmp_items};

/// The result of importing a folder: the records, and one message for each PDF left out.
#[derive(Debug, Default)]
pub struct PdfImported {
    pub refs: Vec<Ref>,
    pub skipped: Vec<String>,
    /// One note per record whose year comes only from the file's own date, not a publication date.
    pub notes: Vec<String>,
}

/// Import a folder of PDFs: every `*.pdf` file, in file-name order. A file that cannot be read
/// or holds no citation is named in `skipped` with the reason; the rest become records.
pub fn import_pdf_folder(dir: &Path) -> Result<PdfImported, String> {
    let read = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<std::path::PathBuf> = read
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
        })
        .collect();
    files.sort();
    let mut out = PdfImported::default();
    for path in files {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("(a PDF file)")
            .to_string();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                out.skipped.push(format!("{name}: cannot read: {e}"));
                continue;
            }
        };
        match import_pdf_bytes_noted(&bytes) {
            Ok((r, note)) => {
                if out.refs.iter().any(|old| old.id == r.id) {
                    out.skipped.push(format!(
                        "{name}: duplicate id {} (another PDF in the folder gives the same id)",
                        r.id
                    ));
                } else {
                    if let Some(n) = note {
                        out.notes.push(format!("{name}: {n}"));
                    }
                    out.refs.push(r);
                }
            }
            Err(why) => out.skipped.push(format!("{name}: {why}")),
        }
    }
    Ok(out)
}

/// One PDF file to one record; the error is the reason the file is left out.
pub fn import_pdf_bytes(bytes: &[u8]) -> Result<Ref, String> {
    import_pdf_bytes_noted(bytes).map(|(r, _)| r)
}

/// One PDF file to one record, and the note on its year when the year comes only from the file's
/// own date (`CreationDate` or `ModDate`) rather than a publication date.
pub fn import_pdf_bytes_noted(bytes: &[u8]) -> Result<(Ref, Option<String>), String> {
    let doc = Document::open(bytes).map_err(|e| format!("not a readable PDF: {e}"))?;
    let xmp = doc.xmp();
    let info = doc.info();
    let texts = page_texts(&doc);
    let scanned: Vec<&str> = xmp
        .iter()
        .map(String::as_str)
        .chain(texts.iter().map(String::as_str))
        .collect();
    let title = find_title(&xmp, info, &texts).ok_or("no title found")?;
    let authors = find_authors(&xmp, info);
    let (year, from_file_date) =
        find_year(&xmp, info).ok_or("no year in the document's metadata")?;
    let doi = find_doi(&scanned);
    let arxiv = find_arxiv(&scanned);
    let isbn = find_isbn(&scanned);
    if doi.is_none() && arxiv.is_none() && isbn.is_none() {
        return Err(
            "no public citation (no DOI, arXiv id or ISBN in the metadata or the first pages)"
                .into(),
        );
    }
    let publisher = find_publisher(&xmp, arxiv.is_some())
        .ok_or("no publisher (the PDF metadata has none; add one or finish the record by hand)")?;
    let kind = if isbn.is_some() {
        "book"
    } else if arxiv.is_some() {
        "preprint"
    } else {
        "article"
    };
    let url = doi
        .as_ref()
        .map(|d| format!("https://doi.org/{d}"))
        .or_else(|| arxiv.as_ref().map(|a| format!("https://arxiv.org/abs/{a}")));
    let id = derive_id(&authors, year, &title);
    let note = from_file_date
        .then(|| format!("year {year} is the file's own date, not a publication date; check it"));
    Ok((
        Ref {
            id,
            authors,
            title,
            year,
            kind: kind.to_string(),
            doi,
            arxiv,
            isbn,
            edition: None,
            publisher,
            url,
            topics: Vec::new(),
            used_by: Vec::new(),
        },
        note,
    ))
}

/// The text of the first pages and of the last page: where the title, the DOI and the ISBN are.
fn page_texts(doc: &Document) -> Vec<String> {
    let pages = doc.pages();
    let n = pages.len();
    let idx: Vec<usize> = if n <= 4 {
        (0..n).collect()
    } else {
        (0..3).chain([n - 1]).collect()
    };
    idx.iter()
        .filter_map(|&i| doc.page_text(&pages[i]).ok())
        .collect()
}

fn find_title(xmp: &Option<String>, info: Option<&Dict>, texts: &[String]) -> Option<String> {
    if let Some(t) = xmp_field(xmp.as_deref(), "dc:title") {
        return Some(t);
    }
    if let Some(Obj::Str(s)) = info.and_then(|d| d.get("Title")) {
        let t = clean_text(&decode_text_bytes(s));
        if !t.is_empty() {
            return Some(t);
        }
    }
    texts.iter().find_map(|t| title_from_text(t))
}

/// The first line of a page that reads as a title: at least three words, none of the marks of
/// a header, a footer or an identifier line.
fn title_from_text(text: &str) -> Option<String> {
    const MARKS: &[&str] = &[
        "arxiv",
        "doi",
        "http",
        "isbn",
        "issn",
        "copyright",
        "all rights",
        "vol.",
        "vol ",
        "no.",
        "issue",
        "journal",
        "preprint",
        "received",
        "accepted",
        "published",
        "printed",
        "library of congress",
        "manuscript",
    ];
    for line in text.lines().take(20) {
        let t = line.trim();
        if t.split_whitespace().count() < 3 || t.chars().count() < 12 {
            continue;
        }
        if t.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let lower = t.to_lowercase();
        if MARKS.iter().any(|m| lower.contains(m)) {
            continue;
        }
        return Some(clean_text(t));
    }
    None
}

fn find_authors(xmp: &Option<String>, info: Option<&Dict>) -> Vec<String> {
    let creators = xmp_items(xmp.as_deref(), "dc:creator");
    if !creators.is_empty() {
        return creators.iter().map(|c| turn_around(c)).collect();
    }
    info.and_then(|d| d.get("Author"))
        .and_then(|o| match o {
            Obj::Str(s) => Some(decode_text_bytes(s)),
            _ => None,
        })
        .map(|r| {
            r.split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(turn_around)
                .collect()
        })
        .unwrap_or_default()
}

/// `Family, Given` for each name; a name already with a comma is kept as written.
fn turn_around(name: &str) -> String {
    if name.contains(',') {
        return name.to_string();
    }
    match name.rsplit_once(' ') {
        Some((given, family)) => format!("{family}, {given}"),
        None => name.to_string(),
    }
}

/// The year, and whether it comes only from the file's own date: a publication date from the
/// metadata first (`dc:date`, then the prism dates); else `CreationDate` or `ModDate`, which is
/// the date the file was produced, not the date the work was published.
fn find_year(xmp: &Option<String>, info: Option<&Dict>) -> Option<(u32, bool)> {
    for tag in ["dc:date", "prism:coverDate", "prism:publicationDate"] {
        if let Some(y) = xmp_field(xmp.as_deref(), tag).as_deref().and_then(year_in) {
            return Some((y, false));
        }
    }
    for key in ["CreationDate", "ModDate"] {
        if let Some(Obj::Str(s)) = info.and_then(|d| d.get(key))
            && let Some(y) = year_in(&decode_text_bytes(s))
        {
            return Some((y, true));
        }
    }
    None
}

/// The first run of four or more digits that reads as a year (a `D:20240103` date or an ISO date).
fn year_in(text: &str) -> Option<u32> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j - i >= 4 {
                let y: u32 = text[i..i + 4].parse().ok()?;
                if (1900..=2100).contains(&y) {
                    return Some(y);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    None
}

fn find_publisher(xmp: &Option<String>, has_arxiv: bool) -> Option<String> {
    xmp_field(xmp.as_deref(), "dc:publisher")
        .or_else(|| xmp_field(xmp.as_deref(), "prism:publicationName"))
        .or_else(|| has_arxiv.then(|| "arXiv".to_string()))
}
