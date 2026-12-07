//! One self-contained HTML page for an analysis: score, verdict, setups, two pictures with the
//! findings marked, and the findings list. No script and no outside request (the page says so in
//! its content security policy), so the part never leaves the computer.
//! Provenance: our own markup.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::render::{View, colour, esc, hex, svg};
use findings::Severity;
use std::fmt::Write;

const CSS: &str = "body{font-family:sans-serif;max-width:1000px;margin:1.5em auto;padding:0 1em;color:#222}\
h1{font-size:1.4em}.score{font-size:2.2em;font-weight:bold}.pics{display:flex;flex-wrap:wrap;gap:8px}\
.pics svg{max-width:100%;height:auto;border:1px solid #ccc}li.f{margin:0 0 1.2em 0;list-style:none;padding-left:.6em;border-left:6px solid #888}\
.n{display:inline-block;min-width:1.6em;text-align:center;color:#fff;border-radius:1em;font-weight:bold;margin-right:.4em}\
.sev{font-weight:bold}ul.fix{margin:.2em 0}.dim{color:#555;font-size:.9em}table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:2px 8px;text-align:left}";

pub fn html(brep: &Brep, a: &Analysis) -> String {
    let mut s = String::new();
    let title = esc(&a.file);
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:\">\
<title>machinability: {title}</title><style>{CSS}</style></head><body>\n"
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
    s.push_str("<ol style=\"padding:0\">\n");
    for (i, f) in a.report.findings.iter().enumerate() {
        let c = hex(colour(f.severity));
        let _ = write!(
            s,
            "<li class=\"f\" style=\"border-color:{c}\"><span class=\"n\" style=\"background:{c}\">{}</span><span class=\"sev\">{}</span> {} <span class=\"dim\">({})</span><br>",
            i + 1,
            sev(f.severity),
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

fn sev(s: Severity) -> &'static str {
    s.label()
}
