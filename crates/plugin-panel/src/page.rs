//! The saved report as one web page (CamCraftLabs#1415), for both plugins: the answer on top, the
//! steps in their order, then the full list, the settings and the version. One file with no script
//! and no outside request; readable on a phone and on paper, light and dark. A plugin gives every
//! text, from its catalog; page_list.rs makes the blocks of the full list.
//! Provenance: our own markup, after the machinability crate's Make it page.

use findings::bidi;
use std::fmt::Write;

/// Text pairs keep at least 4.5:1 in both colour sets; paper is black on white.
const CSS: &str = ":root{color-scheme:light dark;--bg:#fff;--text:#111;--muted:#555;--line:#bbb;--strong:#111}\
@media (prefers-color-scheme:dark){:root{--bg:#161616;--text:#eaeaea;--muted:#b0b0b0;--line:#555;--strong:#eaeaea}}\
*{box-sizing:border-box}\
body{font:1.05rem/1.5 system-ui,sans-serif;max-width:52rem;margin:0 auto;padding:1rem;color:var(--text);background:var(--bg);overflow-wrap:anywhere}\
h1{font-size:1.7rem;line-height:1.2;margin:.4em 0}h2{font-size:1.3rem;margin:1.6em 0 .5em}h3{font-size:1.05rem;margin:0 0 .2em}\
svg{direction:ltr}p{margin:.25em 0}ul{margin:.3em 0;padding-inline-start:1.3em}\
.answer{border:4px solid var(--strong);padding:.7em 1em;margin:1em 0}.answer strong{display:block;font-size:1.5rem;line-height:1.25}\
.pic{margin:1em 0;text-align:center}.pic svg{width:100%;height:auto;max-height:24rem}.pic svg .mv-bg{fill:none}figcaption{color:var(--muted)}\
.b{border-inline-start:4px solid var(--line);padding:.1em 0;padding-inline-start:.9em;margin:.9em 0}.b.must{border-inline-start:10px solid var(--strong)}\
table{border-collapse:collapse;width:100%}th,td{border:1px solid var(--line);padding:.35em .6em;text-align:start;vertical-align:top}th{width:40%}\
footer{margin-top:2em;border-top:1px solid var(--line);padding-top:.6em;color:var(--muted)}\
.notice{color:var(--muted);font-size:.95rem}\
@page{margin:14mm}\
@media print{table{width:99.8%}:root{color-scheme:light;--bg:#fff;--text:#000;--muted:#333;--line:#777;--strong:#000}\
body{font-size:10.5pt;line-height:1.35;max-width:none;padding:0}.b,.answer,.pic,tr{break-inside:avoid}h2,h3{break-after:avoid}.pic svg{max-height:75mm}}";

/// One step or one finding: a heading and its sentences.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Block {
    pub head: String,
    /// It stops the part from being made: a thick bar beside it.
    pub must: bool,
    pub lines: Vec<String>,
}

/// A part of the page under its own heading: sentences, then blocks, then a list. One that has
/// nothing to say is left out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Part {
    pub title: String,
    pub said: Vec<String>,
    pub blocks: Vec<Block>,
    pub list: Vec<String>,
}

/// The part's picture: SVG that our own renderer made, whose texts are escaped there, and the
/// line under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub svg: String,
    pub caption: String,
}

/// The page, in the order in which it is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    /// The language of the texts, as an HTML `lang`.
    pub language: String,
    pub title: String,
    /// The answer and the counts, as on top of the panel.
    pub answer: [String; 2],
    /// Why the part is not ready though nothing may be left to fix.
    pub open: Vec<String>,
    /// The score and the verdict.
    pub verdict: String,
    /// The notice of a machine translation when the report is not in English and its language was
    /// not reviewed by a native speaker (CamCraftLabs#1633); English, like the web pages' notice.
    pub notice: Option<String>,
    pub picture: Option<Picture>,
    /// The steps, the full list, and what else the check says.
    pub parts: Vec<Part>,
    /// The heading and the (name, value) pairs of the settings.
    pub settings: (String, Vec<(String, String)>),
    /// The plugin with its version, and what it does not check.
    pub foot: Vec<String>,
}

/// Escapes a text for HTML, in an element and in an attribute with either quote.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

fn paragraphs(out: &mut String, lines: &[String]) {
    for line in lines {
        let _ = writeln!(out, "<p>{}</p>", esc(line));
    }
}

fn part(out: &mut String, p: &Part) {
    if p.said.is_empty() && p.blocks.is_empty() && p.list.is_empty() {
        return;
    }
    let _ = writeln!(out, "<section><h2>{}</h2>", esc(&p.title));
    paragraphs(out, &p.said);
    for b in &p.blocks {
        let class = if b.must { "b must" } else { "b" };
        let _ = writeln!(out, "<div class=\"{class}\"><h3>{}</h3>", esc(&b.head));
        paragraphs(out, &b.lines);
        out.push_str("</div>\n");
    }
    if !p.list.is_empty() {
        out.push_str("<ul>\n");
        for line in &p.list {
            let _ = writeln!(out, "<li>{}</li>", esc(line));
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</section>\n");
}

/// The page as one HTML file.
pub fn html(page: &Page) -> String {
    let title = esc(&page.title);
    let [answer, counts] = page.answer.each_ref().map(|t| esc(t));
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"{}\"{}><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{title}</title><style>{CSS}</style></head><body>\n<h1>{title}</h1>\n\
<div class=\"answer\"><strong>{answer}</strong>\n<p>{counts}</p>\n",
        esc(&page.language),
        bidi::dir_attribute(&page.language)
    );
    paragraphs(&mut out, &page.open);
    let _ = writeln!(out, "</div>\n<p>{}</p>", esc(&page.verdict));
    if let Some(notice) = &page.notice {
        // The notice is the English one whatever the page's language is, as the web pages keep it.
        let _ = writeln!(out, "<p class=\"notice\" dir=\"ltr\">{}</p>", esc(notice));
    }
    if let Some(p) = &page.picture {
        let caption = esc(&p.caption);
        let _ = writeln!(
            out,
            "<figure class=\"pic\">{}<figcaption>{caption}</figcaption></figure>",
            p.svg
        );
    }
    page.parts.iter().for_each(|p| part(&mut out, p));
    let (heading, settings) = &page.settings;
    let _ = writeln!(out, "<section><h2>{}</h2>\n<table>", esc(heading));
    for (name, value) in settings {
        let (name, value) = (esc(name), esc(value));
        let _ = writeln!(
            out,
            "<tr><th scope=\"row\">{name}</th><td>{value}</td></tr>"
        );
    }
    out.push_str("</table></section>\n<footer>\n");
    paragraphs(&mut out, &page.foot);
    out.push_str("</footer>\n</body></html>\n");
    bidi::page(out, &page.language)
}
