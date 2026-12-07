// Reference records to BibTeX: one entry for each record, with the id as the cite key; written from the public BibTeX format description.
use crate::record::Ref;

/// Export references as BibTeX. A preprint is `@misc` with `eprint` and `archiveprefix`; a report is `@techreport`.
pub fn export_bib(refs: &[Ref]) -> String {
    let mut s = String::new();
    for r in refs {
        let kind = match r.kind.as_str() {
            "article" => "article",
            "report" => "techreport",
            "book" => "book",
            "proceedings" => "inproceedings",
            "thesis" => "phdthesis",
            _ => "misc",
        };
        s.push_str(&format!("@{kind}{{{},\n", r.id));
        if !r.authors.is_empty() {
            // A name without a comma is a corporate or single-word name: braces keep it whole.
            let names: Vec<String> = r
                .authors
                .iter()
                .map(|a| {
                    if a.contains(',') {
                        esc(a)
                    } else {
                        format!("{{{}}}", esc(a))
                    }
                })
                .collect();
            verbatim(&mut s, "author", &names.join(" and "));
        }
        verbatim(&mut s, "title", &format!("{{{}}}", esc(&r.title)));
        line(&mut s, "year", &r.year.to_string());
        if let Some(d) = &r.doi {
            verbatim(&mut s, "doi", d);
        }
        if let Some(a) = &r.arxiv {
            verbatim(&mut s, "eprint", a);
            line(&mut s, "archiveprefix", "arXiv");
        }
        if let Some(i) = &r.isbn {
            line(&mut s, "isbn", i);
        }
        if let Some(e) = &r.edition {
            line(&mut s, "edition", e);
        }
        line(&mut s, "publisher", &r.publisher);
        if r.kind == "preprint" {
            line(&mut s, "pubstate", "prepublished");
        }
        if let Some(u) = &r.url {
            verbatim(&mut s, "url", u);
        }
        s.push_str("}\n\n");
    }
    s
}

fn line(s: &mut String, name: &str, v: &str) {
    s.push_str(&format!("  {name} = {{{}}},\n", esc(v)));
}

/// `doi`, `eprint` and `url` are read verbatim by biblatex: no escapes.
fn verbatim(s: &mut String, name: &str, v: &str) {
    s.push_str(&format!("  {name} = {{{v}}},\n"));
}

/// Escape the characters that BibTeX and LaTeX treat specially. Braces that do not pair up are escaped too,
/// so that the entry stays well formed.
fn esc(s: &str) -> String {
    let mut depth = 0i32;
    let mut balanced = true;
    for ch in s.chars() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                balanced &= depth >= 0;
            }
            _ => {}
        }
    }
    let s = if balanced && depth == 0 {
        s.to_string()
    } else {
        s.replace('{', "\\{").replace('}', "\\}")
    };
    s.replace('&', "\\&")
        .replace('%', "\\%")
        .replace('_', "\\_")
        .replace('#', "\\#")
        .replace('$', "\\$")
}
