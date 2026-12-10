//! One self-contained HTML page for an analysis: score, verdict, setups, two pictures with the
//! findings marked, and the findings list. No script and no outside request (the page says so in
//! its content security policy), so the part never leaves the computer. Light or dark follows the
//! reader's system setting (`prefers-color-scheme`, CamCraftLabs#270): every colour of the page and
//! of the picture backgrounds is a CSS variable; there is no toggle, since the page has no script.
//! Provenance: our own markup.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::render::{View, colour, esc, hex, number_colour, svg};
use findings::Severity;
use std::fmt::Write;

/// The page colours. Text pairs keep at least 4.5:1 (WCAG AA, CamCraftLabs#270), in both sets.
const CSS: &str = ":root{color-scheme:light dark;--bg:#ffffff;--text:#222222;--muted:#555555;--link:#1a4fc4;--border:#cccccc;--pic-bg:#ffffff}\
@media (prefers-color-scheme:dark){:root{--bg:#161616;--text:#e6e6e6;--muted:#aaaaaa;--link:#8ab4ff;--border:#555555;--pic-bg:#1f1f1f}}\
body{font-family:sans-serif;max-width:1000px;margin:1.5em auto;padding:0 1em;color:var(--text);background:var(--bg)}a{color:var(--link)}\
h1{font-size:1.4em}.score{font-size:2.2em;font-weight:bold}.pics{display:flex;flex-wrap:wrap;gap:8px}\
.pics svg{max-width:100%;height:auto;border:1px solid var(--border)}.pics svg .mv-bg{fill:var(--pic-bg)}.pics svg .mv-ring{stroke:var(--pic-bg)}\
.flist{padding:0}li.f{margin:0 0 1.2em 0;list-style:none;padding-left:.6em;border-left:6px solid var(--border)}\
.n{display:inline-block;min-width:1.6em;text-align:center;border-radius:1em;font-weight:bold;margin-right:.4em}\
.sev{font-weight:bold}.fix{margin:.2em 0}.dim{color:var(--muted);font-size:.9em}table{border-collapse:collapse}td,th{border:1px solid var(--border);padding:2px 8px;text-align:left}";

const SEVERITIES: [Severity; 4] = [
    Severity::Unsafe,
    Severity::WillFail,
    Severity::Costly,
    Severity::Note,
];

/// The class of a severity in the page.
fn class(s: Severity) -> &'static str {
    match s {
        Severity::Unsafe => "s-unsafe",
        Severity::WillFail => "s-will-fail",
        Severity::Costly => "s-costly",
        Severity::Note => "s-note",
    }
}

/// The page style: the theme colours, then the severity colours of the picture (the same in both
/// themes, as the picture's faces), with the number on a badge in the colour that keeps 4.5:1.
pub fn css() -> String {
    let mut s = String::from(CSS);
    for sev in SEVERITIES {
        let (k, c, ink) = (class(sev), hex(colour(sev)), hex(number_colour(sev)));
        let _ = write!(
            s,
            "li.f.{k}{{border-left-color:{c}}}.n.{k}{{background:{c};color:{ink}}}"
        );
    }
    s
}

pub fn html(brep: &Brep, a: &Analysis) -> String {
    let mut s = String::new();
    let title = esc(&a.file);
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<title>machinability: {title}</title><style>{}</style></head><body>\n",
        css()
    );
    let _ = writeln!(s, "<h1>Machinability of {title}</h1>");
    let _ = writeln!(
        s,
        "<p><span class=\"score\">{:.0}</span> / 100 &mdash; <strong>{}</strong>. {} setup(s) {}. Part size {:.1} x {:.1} x {:.1} mm.</p>",
        a.score,
        esc(&a.verdict),
        a.setups,
        esc(&a.setup_directions.join(" ")),
        a.bbox_size[0],
        a.bbox_size[1],
        a.bbox_size[2]
    );
    if !a.deductions.is_empty() {
        s.push_str("<table><tr><th>Rule</th><th>Findings</th><th>Points taken off</th></tr>");
        for d in &a.deductions {
            let _ = write!(
                s,
                "<tr><td>{}</td><td>{}</td><td>{:.1}</td></tr>",
                esc(&d.rule_id),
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
    s.push_str("</div>\n<p class=\"dim\">The numbered dot is the finding below; the marked faces are coloured by severity. The second picture is the other corner, for faces the first one hides.</p>\n");
    let _ = writeln!(s, "<h2>Findings ({})</h2>", a.report.findings.len());
    if a.report.findings.is_empty() {
        s.push_str("<p>No findings.</p>\n");
    }
    s.push_str("<ol class=\"flist\">\n");
    for (i, f) in a.report.findings.iter().enumerate() {
        let k = class(f.severity);
        let _ = write!(
            s,
            "<li class=\"f {k}\"><span class=\"n {k}\">{}</span><span class=\"sev\">{}</span> {} <span class=\"dim\">({})</span><br>",
            i + 1,
            f.severity.label(),
            esc(&f.what),
            esc(&f.rule_id)
        );
        if let Some(d) = &f.location.detail {
            let _ = write!(s, "<span class=\"dim\">Where: {}</span><br>", esc(d));
        }
        let _ = write!(s, "Why it matters: {}", esc(&f.why.text));
        if let (Some(m), Some(l)) = (&f.why.measured, &f.why.limit) {
            let _ = write!(s, " (measured {}, limit {})", esc(m), esc(l));
        }
        let src = f.why.source.show();
        if !src.is_empty() {
            let _ = write!(s, " <span class=\"dim\">Source: {}</span>", esc(&src));
        }
        if !f.suggestions.is_empty() {
            s.push_str("<ul class=\"fix\">");
            for g in &f.suggestions {
                let _ = write!(
                    s,
                    "<li>{} <span class=\"dim\">Trade-off: {}</span></li>",
                    esc(&g.fix),
                    esc(&g.trade_off)
                );
            }
            s.push_str("</ul>");
        }
        s.push_str("</li>\n");
    }
    s.push_str("</ol>\n<p class=\"dim\">Screen by point probes on a mesh, not a proof. Limits are rules of thumb that are settings.</p></body></html>\n");
    s
}
