//! The Make it page as one HTML file (CamCraftLabs#1295): on the screen each why opens with a
//! click; printed, it is one side of Letter or A4 without them, in two columns, black on white. No
//! script and no outside request, as page.rs.
//! Provenance: our own markup.

use super::{Line, Section, Sheet};
use crate::render::esc;
use crate::text::{language, t, tr};
use findings::bidi;
use std::fmt::Write;

/// Text pairs keep at least 4.5:1 in both colour sets, as in page.rs.
const CSS: &str = ":root{color-scheme:light dark;--bg:#ffffff;--text:#222222;--muted:#555555;--border:#cccccc;--panel:#f3f6f8;--bad:#a83200}\
@media (prefers-color-scheme:dark){:root{--bg:#161616;--text:#e6e6e6;--muted:#aaaaaa;--border:#555555;--panel:#262626;--bad:#ff9a6b}}\
body{font-family:sans-serif;line-height:1.35;max-width:1000px;margin:1em auto;padding:0 1em;color:var(--text);background:var(--bg)}\
h1{font-size:1.35em;margin:.2em 0}h2{font-size:1.05em;margin:0 0 .2em;border-bottom:2px solid var(--border)}\
main{columns:2 26em;column-gap:1.6em}section{break-inside:avoid;margin:0 0 .9em}\
section.start,section.fix_first{border:2px solid var(--bad);padding:.4em .6em}\
.l{margin:.25em 0}.l.s{padding-inline-start:1.7em;text-indent:-1.7em}.l.s>*{text-indent:0}.l b{display:inline-block;width:1.7em;text-indent:0}\
.notice{color:var(--muted);font-size:.95em}\
svg{direction:ltr}details{margin:0;margin-inline-start:1.7em;color:var(--muted);font-size:.86em}summary{cursor:pointer}details p{margin:.2em 0;overflow-wrap:anywhere}\
.pic svg{width:100%;height:auto;max-height:15em}.pic svg .mv-bg{fill:none}.pic svg polygon{stroke-width:1.4;stroke-linejoin:round}.pic svg .mv-line{stroke:var(--muted)}\
.pic{background:var(--panel);margin:.3em 0}\
@page{margin:9mm}\
@media print{:root{color-scheme:light;--bg:#ffffff;--text:#000000;--muted:#333333;--border:#888888;--panel:#ffffff;--bad:#000000}\
body{font-size:8.4pt;line-height:1.22;margin:0;padding:0;max-width:none}main{columns:2;column-gap:6mm}\
section{margin-bottom:1.7mm}.l{margin:.5mm 0}details{display:none}.pic svg{max-height:26mm}}";

fn line(out: &mut String, l: &Line) {
    let text = esc(&l.text);
    let _ = match l.step {
        Some(n) => write!(out, "<p class=\"l s\"><b>{n}.</b>{text}</p>"),
        None => write!(out, "<p class=\"l\">{text}</p>"),
    };
    let _ = write!(
        out,
        "<details><summary>{}</summary><p>{}</p>",
        esc(t("worksheet.why")),
        esc(&l.why)
    );
    if let Some(s) = &l.source {
        let _ = write!(out, "<p>{}</p>", esc(&tr!("worksheet.source", source = s)));
    }
    out.push_str("</details>\n");
}

fn section(out: &mut String, s: &Section) {
    let _ = writeln!(
        out,
        "<section class=\"{}\"><h2>{}</h2>",
        esc(&s.id),
        esc(&s.title)
    );
    if let Some(p) = &s.picture {
        let _ = write!(out, "<div class=\"pic\">{p}</div>");
    }
    for l in &s.lines {
        line(out, l);
    }
    out.push_str("</section>\n");
}

/// The page. `notice` is the sentence of a machine translation when the page's language was not
/// reviewed by a native speaker (CamCraftLabs#1690): the caller that knows the review mark of the
/// texts hands the sentence over, and the page keeps it in English whatever its language is, as
/// the saved report of the plugins does (`plugin_panel::notice`).
pub fn html(sheet: &Sheet, notice: Option<&str>) -> String {
    let title = esc(&tr!("worksheet.heading", file = sheet.file));
    let notice = match notice {
        Some(n) => format!("<p class=\"notice\" dir=\"ltr\">{}</p>\n", esc(n)),
        None => String::new(),
    };
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"{}\"{}><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<meta name=\"viewport\" content=\"width=device-width\">\
<title>{title}</title><style>{CSS}</style></head><body>\n<h1>{title}</h1>\n{notice}<main>\n",
        language(),
        bidi::dir_attribute(language())
    );
    for s in &sheet.sections {
        section(&mut out, s);
    }
    out.push_str("</main></body></html>\n");
    bidi::page(out, language())
}
