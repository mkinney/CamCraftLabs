//! One self-contained HTML page for an analysis: score, verdict, setups, two pictures with the
//! findings marked, and the findings list. No script and no outside request (the page says so in
//! its content security policy), so the part never leaves the computer.
//! Provenance: our own markup.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::card::{self, Card};
use crate::groups::{self, Group};
use crate::render::{View, colour, esc, hex, svg};
use findings::Finding;
use std::fmt::Write;

const CSS: &str = "body{font-family:sans-serif;max-width:1000px;margin:1.5em auto;padding:0 1em;color:#222}\
h1{font-size:1.4em}.score{font-size:2.2em;font-weight:bold}.pics{display:flex;flex-wrap:wrap;gap:8px}\
.pics svg{max-width:100%;height:auto;border:1px solid #ccc}li.f{margin:0 0 1.6em 0;list-style:none;padding-left:.6em;border-left:6px solid #888}\
li.f p{margin:.3em 0}.n{display:inline-block;min-width:1.6em;text-align:center;color:#fff;border-radius:1em;font-weight:bold;margin-right:.4em}\
.cp{display:flex;flex-wrap:wrap;gap:6px;margin:.4em 0}.cp svg{border:1px solid #ccc;max-width:100%;height:auto}\
.fix{margin:.2em 0}.fix li{margin-bottom:.3em}.to{display:block;color:#666;font-size:.9em}\
.src{margin-top:.5em;font-size:.88em;color:#444;border:1px solid #ddd;background:#f8f8f8;padding:.2em .6em}\
.src ol{margin:.3em 0;padding-left:1.4em}.src a{word-break:break-all}\
.dim{color:#555;font-size:.9em}table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:2px 8px;text-align:left}";

pub fn html(brep: &Brep, a: &Analysis) -> String {
    let mut s = String::new();
    let title = esc(&a.file);
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<title>machinability: {title}</title><style>{CSS}</style></head><body>\n"
    );
    let _ = writeln!(s, "<h1>Machinability of {title}</h1>");
    let _ = writeln!(
        s,
        "<p><span class=\"score\">{:.0}</span> / 100 &mdash; <strong>{}</strong>. {}. Part size {:.1} x {:.1} x {:.1} mm.</p>",
        a.score,
        esc(&a.verdict),
        esc(&a.setups_text),
        a.bbox_size[0],
        a.bbox_size[1],
        a.bbox_size[2]
    );
    if !a.deductions.is_empty() {
        s.push_str("<table><tr><th>Rule</th><th>Problems</th><th>Places</th><th>Points taken off</th></tr>");
        for d in &a.deductions {
            let _ = write!(
                s,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.1}</td></tr>",
                esc(&d.rule_id),
                d.problems,
                d.count,
                d.points
            );
        }
        s.push_str("</table>\n");
    }
    s.push_str("<h2>Pictures</h2><div class=\"pics\">\n");
    for v in [View::Iso, View::IsoBack] {
        s.push_str(&svg(brep, a, v));
    }
    s.push_str("</div>\n<p class=\"dim\">A numbered dot is a place of the problem below with that number; the marked faces are coloured by severity. The second picture is the other corner, for faces the first one hides.</p>\n");
    if a.report.findings.is_empty() {
        // The summary ends "see the notes below": the note at the end of this page.
        let _ = writeln!(s, "<h2>Findings</h2>\n<p>{}</p>", esc(&a.summary));
    } else {
        // The problems and their places (CamCraftLabs#263).
        let _ = writeln!(s, "<h2>Findings: {}</h2>", esc(&a.problems));
    }
    s.push_str("<ol style=\"padding:0\">\n");
    let cards = card::cards(brep, a);
    for g in &a.groups {
        let first = g.findings.first().copied();
        if let (Some(f), Some(k)) = (
            first.and_then(|i| a.report.findings.get(i)),
            first.and_then(|i| cards.get(i)),
        ) {
            finding(&mut s, g, f, k, &a.report.findings);
        }
    }
    s.push_str("</ol>\n<p class=\"dim\" id=\"notes\">Notes: screen by point probes on a mesh, not a proof. Limits are rules of thumb that are settings. What is not checked: docs/machinability.md, section Limits.</p></body></html>\n");
    s
}

/// One finding card: the title, the two pictures, Where, Measured, Why it matters, the fixes,
/// and the sources last in a section that is closed until opened. A problem in several places
/// (CamCraftLabs#263) is one card `g`, from its first finding `f`: its count after the title, no
/// single Where, and its places listed, collapsed, before the sources.
fn finding(s: &mut String, g: &Group, f: &Finding, k: &Card, all: &[Finding]) {
    let c = hex(colour(f.severity));
    let rest = if g.count > 1 {
        format!(": {} places", g.count)
    } else if k.rest.is_empty() {
        String::new()
    } else {
        format!(": {}", esc(&k.rest))
    };
    let _ = write!(
        s,
        "<li class=\"f\" style=\"border-color:{c}\"><p class=\"t\"><span class=\"n\" style=\"background:{c}\">{}</span><strong>{}</strong>{rest} <span class=\"dim\">({}, {})</span></p>",
        g.id + 1,
        esc(&k.title),
        f.severity.label(),
        esc(&f.rule_id)
    );
    let _ = write!(s, "<div class=\"cp\">{}{}</div>", k.closeup, k.sketch);
    if g.count == 1
        && let Some(d) = &f.location.detail
    {
        let _ = write!(s, "<p><strong>Where:</strong> {}</p>", esc(d));
    }
    if let (Some(m), Some(l)) = (&f.why.measured, &f.why.limit) {
        let _ = write!(
            s,
            "<p><strong>Measured:</strong> {}; limit {}</p>",
            esc(m),
            esc(l)
        );
    }
    let _ = write!(
        s,
        "<p><strong>Why it matters:</strong> {}</p>",
        esc(&f.why.text)
    );
    if f.suggestions.is_empty() {
        if let Some(r) = &f.no_safe_suggestion {
            let _ = write!(s, "<p><strong>Fix:</strong> no safe fix: {}</p>", esc(r));
        }
    } else {
        s.push_str("<p class=\"lbl\"><strong>Fix:</strong></p><ul class=\"fix\">");
        for g in &f.suggestions {
            let _ = write!(
                s,
                "<li>{}<span class=\"to\">Trade-off: {}</span></li>",
                esc(&g.fix),
                esc(&g.trade_off)
            );
        }
        s.push_str("</ul>");
    }
    if g.count > 1 {
        let _ = write!(
            s,
            "<details><summary>{} places</summary><ol class=\"places\">",
            g.count
        );
        for p in g.findings.iter().filter_map(|&i| all.get(i)) {
            let _ = write!(s, "<li class=\"p\">{}</li>", esc(&groups::place(p)));
        }
        s.push_str("</ol></details>");
    }
    let _ = write!(
        s,
        "<details class=\"src\"><summary><strong>Sources</strong> ({})</summary><ol>",
        k.sources.len()
    );
    for x in &k.sources {
        s.push_str("<li>");
        s.push_str(&esc(&x.before));
        if let Some(u) = &x.url {
            let u = esc(u);
            let _ = write!(
                s,
                "<a href=\"{u}\" target=\"_blank\" rel=\"noopener\">{u}</a>"
            );
        }
        s.push_str(&esc(&x.after));
        s.push_str("</li>");
    }
    s.push_str("</ol></details></li>\n");
}
