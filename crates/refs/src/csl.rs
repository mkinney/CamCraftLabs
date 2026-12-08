// CSL-JSON references to and from reference records, written from the public Citation Styles Language JSON schema.
use crate::identifiers::{find_arxiv, find_isbn};
use crate::import::{Imported, derive_id, strip_prefix};
use crate::record::Ref;
use serde_json::{Value, json};

/// Import a CSL-JSON array or one CSL-JSON item. A record without a public citation, a title, a year
/// or a publisher is left out with a reason. Keywords become topics.
pub fn import_csl(text: &str) -> Result<Imported, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let value: Value = serde_json::from_str(text).map_err(|e| format!("CSL-JSON: {e}"))?;
    let mut out = Imported::default();
    match value {
        Value::Array(items) => {
            for (number, item) in items.iter().enumerate() {
                finish(item, number + 1, &mut out);
            }
        }
        Value::Object(item) => finish(&Value::Object(item), 1, &mut out),
        _ => return Err("CSL-JSON: the top level is an item or an array of items".into()),
    }
    Ok(out)
}

fn finish(item: &Value, number: usize, out: &mut Imported) {
    match item_to_ref(item) {
        Ok(record) => out.refs.push(record),
        Err(why) => out.skipped.push(format!("item {number}: {why}")),
    }
}

fn item_to_ref(item: &Value) -> Result<Ref, String> {
    let title = text(item, &["title"]).ok_or("no title")?;
    let year = year(item).ok_or("no year")?;
    let csl_type = text(item, &["type"]).unwrap_or_else(|| "misc".into());
    let local_id = text(item, &["id"]);
    let doi = text(item, &["DOI", "doi"]).map(|value| {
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
    let archive = text(item, &["archive"]);
    let archive_location = text(item, &["archive_location"]);
    let url = text(item, &["URL", "url"]);
    let status = text(item, &["status"]);
    let arxiv = arxiv_id(
        archive.as_deref(),
        archive_location.as_deref(),
        url.as_deref(),
        doi.is_some(),
    );
    let isbn = text(item, &["ISBN", "isbn"]).and_then(|value| {
        let labelled = format!("ISBN {value}");
        find_isbn(std::slice::from_ref(&labelled.as_str()))
    });
    if doi.is_none() && arxiv.is_none() && isbn.is_none() {
        return Err("no public citation (needs a DOI, arXiv id or ISBN)".into());
    }
    let authors = authors(item);
    let publisher = text(item, &["publisher"])
        .or_else(|| text(item, &["container-title"]))
        .or_else(|| {
            archive
                .filter(|value| value.eq_ignore_ascii_case("arxiv"))
                .map(|_| "arXiv".to_string())
        })
        .or_else(|| arxiv.as_ref().map(|_| "arXiv".to_string()))
        .ok_or("no publisher or container title")?;
    let export_url = match (&doi, &arxiv) {
        (Some(d), _) => Some(format!("https://doi.org/{d}")),
        (None, Some(a)) => Some(format!("https://arxiv.org/abs/{a}")),
        _ => None,
    };
    let topics = keywords(item);
    let id = match local_id {
        Some(id)
            if !id.is_empty()
                && id
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit()) =>
        {
            id
        }
        _ => derive_id(&authors, year, &title),
    };
    Ok(Ref {
        id,
        authors,
        title,
        year,
        kind: kind_of(&csl_type, arxiv.is_some(), status.as_deref()),
        doi,
        arxiv,
        isbn,
        edition: edition(item),
        publisher,
        url: export_url,
        topics,
        used_by: Vec::new(),
    })
}

fn arxiv_id(
    archive: Option<&str>,
    archive_location: Option<&str>,
    url: Option<&str>,
    has_doi: bool,
) -> Option<String> {
    if let (Some(archive), Some(location)) = (archive, archive_location) {
        let labelled = format!("{archive} {location}");
        if let Some(id) = find_arxiv(std::slice::from_ref(&labelled.as_str())) {
            return Some(id);
        }
    }
    if !has_doi && let Some(url) = url {
        return find_arxiv(std::slice::from_ref(&url));
    }
    None
}

fn get<'item>(item: &'item Value, names: &[&str]) -> Option<&'item Value> {
    let object = item.as_object()?;
    names.iter().find_map(|name| object.get(*name))
}

fn text(item: &Value, names: &[&str]) -> Option<String> {
    get(item, names)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn authors(item: &Value) -> Vec<String> {
    let Some(value) = get(item, &["author"]) else {
        return Vec::new();
    };
    let values: Vec<&Value> = match value {
        Value::Array(items) => items.iter().collect(),
        _ => vec![value],
    };
    values
        .iter()
        .filter_map(|value| author_text(value))
        .collect()
}

fn author_text(value: &Value) -> Option<String> {
    if let Some(name) = value.as_str() {
        return Some(name.trim().to_string());
    }
    if let Some(literal) = text(value, &["literal"]) {
        return Some(literal);
    }
    let family = text(value, &["family"])?;
    let given = text(value, &["given"]).unwrap_or_default();
    if given.is_empty() {
        Some(family)
    } else {
        Some(format!("{family}, {given}"))
    }
}

fn year(item: &Value) -> Option<u32> {
    let issued = get(item, &["issued"])?;
    if let Some(parts) = issued.get("date-parts").and_then(Value::as_array) {
        let first = parts.first()?.as_array()?.first()?;
        if let Some(year) = first.as_u64().and_then(|year| u32::try_from(year).ok()) {
            return Some(year);
        }
        return first.as_str().and_then(year_in);
    }
    issued
        .as_str()
        .map(str::to_string)
        .or_else(|| text(issued, &["raw", "literal"]))
        .and_then(|value| year_in(&value))
}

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

fn edition(item: &Value) -> Option<String> {
    text(item, &["edition"]).or_else(|| {
        get(item, &["edition"])
            .and_then(Value::as_u64)
            .map(|value| value.to_string())
    })
}

fn keywords(item: &Value) -> Vec<String> {
    let Some(value) = get(item, &["keyword"]) else {
        return Vec::new();
    };
    let values: Vec<&Value> = match value {
        Value::Array(items) => items.iter().collect(),
        _ => vec![value],
    };
    let mut out = Vec::new();
    for value in values {
        if let Some(topic) = value
            .as_str()
            .map(str::trim)
            .filter(|topic| !topic.is_empty())
            && !out.iter().any(|existing: &String| existing == topic)
        {
            out.push(topic.to_string());
        }
    }
    out
}

fn kind_of(csl_type: &str, has_arxiv: bool, status: Option<&str>) -> String {
    match csl_type.to_ascii_lowercase().as_str() {
        "article-journal" | "article" | "article-magazine" | "article-newspaper" => "article",
        "book" | "chapter" | "entry-encyclopedia" => "book",
        "paper-conference" => "proceedings",
        "thesis" => "thesis",
        "report" if has_arxiv || status == Some("prepublished") => "preprint",
        "preprint" => "preprint",
        "report" => "report",
        _ => "misc",
    }
    .to_string()
}

/// Export references as a CSL-JSON array. `used_by` is Labs-internal and has no CSL-JSON field, so it is not written.
pub fn export_csl(refs: &[Ref]) -> Result<String, String> {
    let items: Vec<Value> = refs.iter().map(csl_item).collect();
    let mut text = serde_json::to_string_pretty(&Value::Array(items))
        .map_err(|e| format!("CSL-JSON export: {e}"))?;
    text.push('\n');
    Ok(text)
}

fn csl_item(record: &Ref) -> Value {
    let mut item = serde_json::Map::new();
    item.insert("id".into(), json!(record.id));
    item.insert("type".into(), json!(csl_type(&record.kind)));
    if !record.authors.is_empty() {
        item.insert(
            "author".into(),
            Value::Array(record.authors.iter().map(|name| csl_author(name)).collect()),
        );
    }
    item.insert("title".into(), json!(record.title));
    item.insert("issued".into(), json!({"date-parts": [[record.year]]}));
    if let Some(doi) = &record.doi {
        item.insert("DOI".into(), json!(doi));
    }
    if let Some(arxiv) = &record.arxiv {
        item.insert("archive".into(), json!("arXiv"));
        item.insert("archive_location".into(), json!(format!("arXiv:{arxiv}")));
    }
    if record.kind == "preprint" {
        item.insert("status".into(), json!("prepublished"));
    }
    if let Some(isbn) = &record.isbn {
        item.insert("ISBN".into(), json!(isbn));
    }
    if let Some(edition) = &record.edition {
        item.insert("edition".into(), json!(edition));
    }
    item.insert("publisher".into(), json!(record.publisher));
    if matches!(record.kind.as_str(), "article" | "proceedings") {
        item.insert("container-title".into(), json!(record.publisher));
    }
    if let Some(url) = &record.url {
        item.insert("URL".into(), json!(url));
    }
    if !record.topics.is_empty() {
        item.insert(
            "keyword".into(),
            Value::Array(record.topics.iter().map(|topic| json!(topic)).collect()),
        );
    }
    Value::Object(item)
}

fn csl_type(kind: &str) -> &'static str {
    match kind {
        "article" => "article-journal",
        "book" => "book",
        "preprint" | "report" => "report",
        "proceedings" => "paper-conference",
        "thesis" => "thesis",
        _ => "misc",
    }
}

fn csl_author(name: &str) -> Value {
    match name.split_once(',') {
        Some((family, given)) => json!({"family": family.trim(), "given": given.trim()}),
        None => json!({"literal": name}),
    }
}
