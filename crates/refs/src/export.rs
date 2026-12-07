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
            line(&mut s, "author", &r.authors.join(" and "));
        }
        line(&mut s, "title", &format!("{{{}}}", esc(&r.title)));
        line(&mut s, "year", &r.year.to_string());
        if let Some(d) = &r.doi {
            line(&mut s, "doi", d);
        }
        if let Some(a) = &r.arxiv {
            line(&mut s, "eprint", a);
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
            line(&mut s, "url", u);
        }
        s.push_str("}\n\n");
    }
    s
}

fn line(s: &mut String, name: &str, v: &str) {
    s.push_str(&format!("  {name} = {{{}}},\n", esc(v)));
}

/// Escape the characters that BibTeX and LaTeX treat specially.
fn esc(s: &str) -> String {
    s.replace('&', "\\&")
        .replace('%', "\\%")
        .replace('_', "\\_")
        .replace('#', "\\#")
        .replace('$', "\\$")
}
