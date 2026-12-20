//! One self-contained HTML page for an analysis: score, verdict, setups, two pictures with the
//! findings marked, and the findings list. No script and no outside request (the page says so in
//! its content security policy), so the part never leaves the computer. Light or dark follows the
//! reader's system setting (`prefers-color-scheme`, CamCraftLabs#270): every colour of the page, of
//! the picture backgrounds and of the close-ups and sketches is a CSS variable; there is no toggle,
//! since the page has no script. On the Labs site the shared top bar (CamCraftLabs#427) sets
//! `data-theme` on <html> from the visitor's saved choice before the first paint; the style follows
//! that attribute too, with the same dark set as the system setting, so the colours inside the
//! pictures follow the bar's button. Alone, with no such attribute, the page follows the system
//! setting.
//! Provenance: our own markup.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::card::{self, Card};
use crate::groups::{self, Group};
use crate::pictures;
use crate::render::{View, colour, esc, hex, number_colour, svg};
use crate::summary;
use crate::table;
use findings::{Finding, Severity};
use std::fmt::Write;

/// The page colours. Text pairs keep at least 4.5:1 (WCAG AA, CamCraftLabs#270), in both sets.
const CSS: &str = ":root{color-scheme:light dark;--bg:#ffffff;--text:#222222;--muted:#555555;--link:#1a4fc4;--border:#cccccc;--pic-bg:#ffffff;--panel:#f8f8f8}\
@media (prefers-color-scheme:dark){:root:not([data-theme=\"light\"]){color-scheme:dark;--bg:#161616;--text:#e6e6e6;--muted:#aaaaaa;--link:#8ab4ff;--border:#555555;--pic-bg:#1f1f1f;--panel:#262626}}\
:root[data-theme=\"dark\"]{color-scheme:dark;--bg:#161616;--text:#e6e6e6;--muted:#aaaaaa;--link:#8ab4ff;--border:#555555;--pic-bg:#1f1f1f;--panel:#262626}\
:root[data-theme=\"light\"]{color-scheme:light}\
body{font-family:sans-serif;max-width:1000px;margin:1.5em auto;padding:0 1em;color:var(--text);background:var(--bg)}a{color:var(--link)}\
h1{font-size:1.4em}.score{font-size:2.2em;font-weight:bold}.pics{display:flex;flex-wrap:wrap;gap:8px}\
.pics svg{max-width:100%;height:auto;border:1px solid var(--border)}.pics svg .mv-bg{fill:var(--pic-bg)}.pics svg .mv-ring{stroke:var(--pic-bg)}\
.flist{padding:0}li.f{margin:0 0 1.6em 0;list-style:none;padding-left:.6em;border-left:6px solid var(--border)}\
li.f p{margin:.3em 0}.n{display:inline-block;min-width:1.6em;text-align:center;border-radius:1em;font-weight:bold;margin-right:.4em}\
.cp{display:flex;flex-wrap:wrap;gap:6px;margin:.4em 0}.cp svg{border:1px solid var(--border);max-width:100%;height:auto}\
.fix{margin:.2em 0}.fix li{margin-bottom:.3em}.to{display:block;color:var(--muted);font-size:.9em}\
.src{margin-top:.5em;font-size:.88em;color:var(--muted);border:1px solid var(--border);background:var(--panel);padding:.2em .6em}\
.src ol{margin:.3em 0;padding-left:1.4em}.src a{word-break:break-all}\
.dim{color:var(--muted);font-size:.9em}table{border-collapse:collapse}td,th{border:1px solid var(--border);padding:2px 8px;text-align:left}\
.num{text-align:right;font-variant-numeric:tabular-nums}.rid{color:var(--muted);font-size:.8em}\
.dot{display:inline-block;width:.7em;height:.7em;border-radius:50%;margin-right:.4em}";

const SEVERITIES: [Severity; 4] = [
    Severity::Unsafe,
    Severity::WillFail,
    Severity::Costly,
    Severity::Note,
];

/// The class of a severity in the page.
pub fn class(s: Severity) -> &'static str {
    match s {
        Severity::Unsafe => "s-unsafe",
        Severity::WillFail => "s-will-fail",
        Severity::Costly => "s-costly",
        Severity::Note => "s-note",
    }
}

/// The page style: the theme colours (the system setting and the `data-theme` attribute the site's
/// top bar sets, CamCraftLabs#427), then the severity colours of the picture (the same in both
/// themes, as the picture's faces), with the number on a badge in the colour that keeps 4.5:1.
pub fn css() -> String {
    let mut s = String::from(CSS);
    for sev in SEVERITIES {
        let (k, c, ink) = (class(sev), hex(colour(sev)), hex(number_colour(sev)));
        let _ = write!(
            s,
            "li.f.{k}{{border-left-color:{c}}}.n.{k}{{background:{c};color:{ink}}}.dot.{k}{{background:{c}}}"
        );
    }
    // The card that a title of the score table links to (CamCraftLabs#282), in the chosen yellow.
    s.push_str("li.f:target{outline:3px solid #f0e442}");
    // The close-up and the sketch of each finding follow the theme too (CamCraftLabs#270).
    let _ = write!(
        s,
        ":root{{{}}}@media (prefers-color-scheme:dark){{:root:not([data-theme=\"light\"]){{{}}}}}:root[data-theme=\"dark\"]{{{}}}{}",
        pictures::picture_vars(false),
        pictures::picture_vars(true),
        pictures::picture_vars(true),
        pictures::picture_rules(".cp svg")
    );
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
        "<p><span class=\"score\">{:.0}</span> / 100 &mdash; <strong>{}</strong>. {}. Part size {:.1} x {:.1} x {:.1} mm.</p>",
        a.score,
        esc(&a.verdict),
        esc(&a.setups_text),
        a.bbox_size[0],
        a.bbox_size[1],
        a.bbox_size[2]
    );
    // The setup plan (CamCraftLabs#336): the faces each setup cuts and how it is held.
    if !a.setup_plan.is_empty() {
        s.push_str("<ul class=\"plan\">");
        for p in &a.setup_plan {
            let _ = write!(s, "<li>Setup {}</li>", esc(&crate::plan::setup_text(p)));
        }
        s.push_str("</ul>\n");
    }
    // The tools that are no finding (CamCraftLabs#425): a stock chamfer tool for each chamfer.
    if !a.tools.is_empty() {
        s.push_str("<p>Tools, no finding:</p><ul class=\"tools\">\n");
        for t in &a.tools {
            let _ = writeln!(s, "<li>{}: {}</li>", esc(&t.rule_id), esc(&t.text));
        }
        s.push_str("</ul>\n");
    }
    // The score table (CamCraftLabs#282): each title links to the card of the rule's first
    // problem below (its id is `f` and the card number).
    s.push_str(&table::html(&a.deductions, |rule| {
        a.groups
            .iter()
            .find(|g| g.rule_id == rule)
            .map(|g| format!("f{}", g.id + 1))
    }));
    if a.report.findings.is_empty() {
        clean(&mut s, brep, a);
    } else {
        s.push_str("<h2>Pictures</h2><div class=\"pics\">\n");
        for v in [View::Iso, View::IsoBack] {
            s.push_str(&svg(brep, a, v));
        }
        s.push_str("</div>\n<p class=\"dim\">A numbered dot is a place of the problem below with that number; the marked faces are coloured by severity. The second picture is the other corner, for faces the first one hides.</p>\n");
        // The problems and their places (CamCraftLabs#263).
        let _ = writeln!(s, "<h2>Findings: {}</h2>", esc(&a.problems));
        s.push_str("<ol class=\"flist\">\n");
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
        s.push_str("</ol>\n");
    }
    s.push_str("<p class=\"dim\" id=\"notes\">Notes: screen by point probes on a mesh, not a proof. Limits are rules of thumb that are settings. What is not checked: docs/machinability.md, section Limits.</p></body></html>\n");
    s
}

/// A report with no findings (CamCraftLabs#337, docs/decisions/337-clean-report.md): one plain
/// picture of the part labelled "The part" (no dots, so no dot legend and no second corner), the
/// one-line headline, the checks that ran in a closed list, one per line, and "Not checked" as a
/// link to the notes at the end of the page.
fn clean(s: &mut String, brep: &Brep, a: &Analysis) {
    s.push_str("<h2>The part</h2><div class=\"pics\">\n");
    s.push_str(&svg(brep, a, View::Iso));
    let _ = write!(
        s,
        "</div>\n<h2>Findings</h2>\n<p class=\"clean\"><strong>{}</strong></p>\n<details class=\"checks\"><summary>{}</summary><ul>",
        summary::no_problems(),
        esc(&summary::checks_label(a.checks.len()))
    );
    for c in &a.checks {
        let _ = write!(s, "<li>{}</li>", esc(&groups::capital(c)));
    }
    s.push_str(
        "</ul></details>\n<p>Not checked: see the <a href=\"#notes\">notes below</a>.</p>\n",
    );
}

/// One finding card: the title, the two pictures, Where, Measured, Why it matters, the fixes,
/// and the sources last in a section that is closed until opened. A problem in several places
/// (CamCraftLabs#263) is one card `g`, from its first finding `f`: its count after the title, no
/// single Where, and its places listed, collapsed, before the sources. A card with neither a
/// close-up nor a sketch (the mold page, CamCraftLabs#237) has no picture row.
pub fn finding(s: &mut String, g: &Group, f: &Finding, k: &Card, all: &[Finding]) {
    let c = class(f.severity);
    let rest = if g.count > 1 {
        format!(": {} places", g.count)
    } else if k.rest.is_empty() {
        String::new()
    } else {
        format!(": {}", esc(&k.rest))
    };
    let _ = write!(
        s,
        "<li class=\"f {c}\" id=\"f{}\"><p class=\"t\"><span class=\"n {c}\">{}</span><strong>{}</strong>{rest} <span class=\"dim\">({}, {})</span></p>",
        g.id + 1,
        g.id + 1,
        esc(&k.title),
        f.severity.label(),
        esc(&f.rule_id)
    );
    if !(k.closeup.is_empty() && k.sketch.is_empty()) {
        let _ = write!(s, "<div class=\"cp\">{}{}</div>", k.closeup, k.sketch);
    }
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
