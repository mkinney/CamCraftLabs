// RIS records to reference records: the two-character tag format of the public RIS specification, metadata only.
use crate::identifiers::{find_arxiv, find_isbn};
use crate::import::{Imported, derive_id, strip_prefix};
use crate::record::Ref;
use std::collections::BTreeMap;

/// Import RIS text. A record without a known type, a public citation, a title, a year or a publisher
/// is left out with a reason. Keywords become topics.
pub fn import_ris(text: &str) -> Result<Imported, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Imported::default();
    for (index, fields) in parse(text)?.into_iter().enumerate() {
        let number = index + 1;
        match record_to_ref(&fields) {
            Ok(record) => out.refs.push(record),
            Err(why) => out.skipped.push(format!("record {number}: {why}")),
        }
    }
    Ok(out)
}

/// Parse RIS records between `ER` lines. Unknown tags are kept so a record can use the tags this reader knows.
fn parse(text: &str) -> Result<Vec<BTreeMap<String, Vec<String>>>, String> {
    let mut out = Vec::new();
    let mut fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut number = 0;
    for (line_number, line) in text.lines().enumerate() {
        let Some((tag, value)) = tagged(line) else {
            continue;
        };
        if tag == "ER" {
            number += 1;
            if fields.is_empty() {
                return Err(format!(
                    "line {}: record {number} has no fields",
                    line_number + 1
                ));
            }
            out.push(std::mem::take(&mut fields));
            continue;
        }
        fields.entry(tag).or_default().push(value);
    }
    if !fields.is_empty() {
        return Err(format!("record {}: no ER line", number + 1));
    }
    Ok(out)
}

/// A RIS line is a two-character tag, two spaces, a dash and the value.
fn tagged(line: &str) -> Option<(String, String)> {
    let tag = line.get(..2)?.to_ascii_uppercase();
    let rest = line[2..].trim_start();
    let value = rest.strip_prefix('-')?.trim().to_string();
    Some((tag, value))
}

fn first(fields: &BTreeMap<String, Vec<String>>, tags: &[&str]) -> Option<String> {
    tags.iter().find_map(|tag| {
        fields
            .get(*tag)
            .and_then(|values| values.first())
            .filter(|value| !value.is_empty())
            .cloned()
    })
}

fn record_to_ref(fields: &BTreeMap<String, Vec<String>>) -> Result<Ref, String> {
    let title = first(fields, &["T1", "TI"]).ok_or("no title")?;
    let year = first(fields, &["PY", "Y1"])
        .and_then(|value| year_in(&value))
        .ok_or("no year")?;
    let ris_type = first(fields, &["TY"]).ok_or("no RIS type")?;
    let kind = kind_of(&ris_type).ok_or(format!("unknown RIS type {ris_type}"))?;
    let doi = first(fields, &["DO"]).map(|value| {
        strip_prefix(
            &value,
            &[
                "https://doi.org/",
                "http://doi.org/",
                "https://dx.doi.org/",
                "http://dx.doi.org/",
                "doi:",
            ],
        )
    });
    let arxiv =
        first(fields, &["UR"]).and_then(|value| find_arxiv(std::slice::from_ref(&value.as_str())));
    let isbn = first(fields, &["SN"]).and_then(|value| {
        let labelled = format!("ISBN {value}");
        find_isbn(std::slice::from_ref(&labelled.as_str()))
    });
    if doi.is_none() && arxiv.is_none() && isbn.is_none() {
        return Err("no public citation (needs a DOI, arXiv id or ISBN)".into());
    }
    let authors = fields
        .get("AU")
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<String>>();
    let publisher = first(fields, &["PB", "JO", "T2"])
        .or_else(|| arxiv.as_ref().map(|_| "arXiv".to_string()))
        .ok_or("no publisher, journal or proceeding title")?;
    let url = match (&doi, &arxiv) {
        (Some(d), _) => Some(format!("https://doi.org/{d}")),
        (None, Some(a)) => Some(format!("https://arxiv.org/abs/{a}")),
        _ => None,
    };
    let mut topics = Vec::new();
    if let Some(values) = fields.get("KW") {
        for topic in values {
            if !topic.is_empty() && !topics.contains(topic) {
                topics.push(topic.clone());
            }
        }
    }
    Ok(Ref {
        id: derive_id(&authors, year, &title),
        authors,
        title,
        year,
        kind,
        doi,
        arxiv,
        isbn,
        edition: first(fields, &["ET"]),
        publisher,
        url,
        topics,
        used_by: Vec::new(),
    })
}

/// The first four ASCII digits of a RIS date, which may carry a time or slash-separated parts.
fn year_in(value: &str) -> Option<u32> {
    let mut run = String::new();
    for ch in value.chars() {
        if ch.is_ascii_digit() {
            run.push(ch);
            if run.len() == 4 {
                return run.parse().ok();
            }
        } else {
            run.clear();
        }
    }
    None
}

fn kind_of(ris_type: &str) -> Option<String> {
    let kind = match ris_type.to_ascii_uppercase().as_str() {
        "JOUR" => "article",
        "BOOK" => "book",
        "CHAP" => "book",
        "RPRT" => "report",
        "CPAPER" | "CONF" => "proceedings",
        "THES" => "thesis",
        _ => return None,
    };
    Some(kind.to_string())
}
