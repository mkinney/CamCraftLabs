//! The recipe's page: one HTML file with no script and no outside request, to read on the screen
//! or to print and take to the bench. What can hurt somebody stands first.
//! Provenance: our own code.

use crate::svg::escape;
use crate::text::t;
use crate::thing::{Recipe, Table, Thing};
use serde_json::Value;
use std::fmt::Write as _;

const STYLE: &str = "\
body{font:15px/1.45 Helvetica,Arial,sans-serif;color:#111;background:#fff;max-width:190mm;margin:8mm auto;padding:0 4mm}\
h1{font-size:24px;margin:0 0 2px}h2{font-size:17px;margin:18px 0 6px}p{margin:4px 0}\
.danger{border:2px solid #a00;border-radius:4px;padding:6px 12px;margin:10px 0}.danger h2{margin:2px 0;color:#a00}\
ul,ol{margin:4px 0;padding-left:22px}li{margin:4px 0}\
table{border-collapse:collapse;margin:6px 0}td,th{border:1px solid #bbb;padding:3px 8px;text-align:left;vertical-align:top}th{background:#eee}\
figure{margin:10px 0;break-inside:avoid}figcaption{font-size:13px;color:#333}svg{max-width:100%}\
.two{display:flex;flex-wrap:wrap;gap:0 28px}.small{font-size:12.5px;color:#333}\
@page{margin:10mm}@media print{body{margin:0;padding:0;max-width:none;font-size:12px}svg{max-width:none}h2,tr{break-after:avoid}}";

/// The sources of `thing` named by `ids`: (what it is, its address), in the order of `ids`.
pub fn sources(thing: &Thing, ids: &[&str]) -> Vec<(String, String)> {
    let all: Value = serde_json::from_str(thing.sources).unwrap_or(Value::Null);
    let get = |id: &str, k: &str| {
        all.get(id)
            .and_then(|s| s.get(k))
            .and_then(Value::as_str)
            .map(String::from)
    };
    ids.iter()
        .filter_map(|id| Some((get(id, "text")?, get(id, "url")?)))
        .collect()
}

fn list(out: &mut String, tag: &str, items: &[String]) {
    let _ = write!(out, "<{tag}>");
    for item in items {
        let _ = write!(out, "<li>{}</li>", escape(item));
    }
    let _ = writeln!(out, "</{tag}>");
}

fn heading(out: &mut String, key: &str) {
    let _ = writeln!(out, "<h2>{}</h2>", escape(&t(key)));
}

fn pairs(out: &mut String, rows: &[(String, String)]) {
    out.push_str("<table>");
    for (a, b) in rows {
        let _ = write!(out, "<tr><th>{}</th><td>{}</td></tr>", escape(a), escape(b));
    }
    out.push_str("</table>\n");
}

fn table(out: &mut String, table: &Table) {
    out.push_str("<table><tr>");
    for h in &table.head {
        let _ = write!(out, "<th>{}</th>", escape(h));
    }
    out.push_str("</tr>");
    for row in &table.rows {
        out.push_str("<tr>");
        for cell in row {
            let _ = write!(out, "<td>{}</td>", escape(cell));
        }
        out.push_str("</tr>");
    }
    let _ = writeln!(
        out,
        "</table>\n<p class=\"small\">{}</p>",
        escape(&table.note)
    );
}

/// The page of `recipe`. `checked` says what was checked on the drawn bodies; it is empty when the
/// page is made without a design.
pub fn html(thing: &Thing, recipe: &Recipe, checked: &[String]) -> String {
    let mut o = String::new();
    let _ = writeln!(
        o,
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{}</title><style>{STYLE}</style></head><body>",
        escape(&recipe.title)
    );
    let _ = writeln!(o, "<h1>{}</h1>", escape(&recipe.title));
    let _ = writeln!(o, "<p>{}</p>", escape(&recipe.does));
    o.push_str("<div class=\"danger\">");
    heading(&mut o, "page.danger");
    list(&mut o, "ul", &recipe.dangers);
    o.push_str("</div>\n");
    let _ = writeln!(o, "<p><strong>{}</strong></p>", escape(&recipe.made));
    heading(&mut o, "page.words");
    pairs(&mut o, &recipe.words);
    if let Some(p) = recipe.pictures.first() {
        figure(&mut o, p);
    }
    heading(&mut o, "page.sizes");
    pairs(&mut o, &recipe.sizes);
    o.push_str("<div class=\"two\"><div>");
    heading(&mut o, "page.buy");
    list(&mut o, "ul", &recipe.buy);
    o.push_str("</div><div>");
    heading(&mut o, "page.tools");
    list(&mut o, "ul", &recipe.tools);
    o.push_str("</div></div>\n");
    for p in recipe.pictures.iter().skip(1) {
        figure(&mut o, p);
    }
    heading(&mut o, "page.steps");
    o.push_str("<ol>");
    for s in &recipe.steps {
        let _ = write!(
            o,
            "<li><strong>{}</strong> {}</li>",
            escape(&s.title),
            escape(&s.text)
        );
    }
    o.push_str("</ol>\n");
    heading(&mut o, "page.ways");
    table(&mut o, &recipe.ways);
    if !checked.is_empty() {
        heading(&mut o, "page.checked");
        list(&mut o, "ul", checked);
    }
    heading(&mut o, "page.limits");
    list(&mut o, "ul", &recipe.limits);
    heading(&mut o, "page.sources");
    o.push_str("<ol class=\"small\">");
    for (what, url) in sources(thing, &recipe.sources) {
        let u = escape(&url);
        let _ = write!(
            o,
            "<li>{} <a href=\"{u}\" rel=\"noopener\">{u}</a></li>",
            escape(&what)
        );
    }
    o.push_str("</ol>\n</body></html>\n");
    o
}

fn figure(out: &mut String, p: &crate::thing::Picture) {
    let _ = writeln!(
        out,
        "<figure>{}<figcaption>{}</figcaption></figure>",
        p.svg,
        escape(&p.caption)
    );
}
