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
use crate::hints::{self, Hint};
use crate::pictures;
use crate::render::{View, colour, esc, hex, number_colour, svg, svg_of};
use crate::summary;
use crate::table;
use crate::text::{f0, f1, full_stop, language, one_or, t, tr};
use findings::catalog::fill;
use findings::{Finding, Severity, bidi};
use std::fmt::{Display, Write};

/// The page colours. Text pairs keep at least 4.5:1 (WCAG AA, CamCraftLabs#270), in both sets.
const CSS: &str = ":root{color-scheme:light dark;--bg:#ffffff;--text:#222222;--muted:#555555;--link:#1a4fc4;--border:#cccccc;--pic-bg:#ffffff;--panel:#f8f8f8}\
@media (prefers-color-scheme:dark){:root:not([data-theme=\"light\"]){color-scheme:dark;--bg:#161616;--text:#e6e6e6;--muted:#aaaaaa;--link:#8ab4ff;--border:#555555;--pic-bg:#1f1f1f;--panel:#262626}}\
:root[data-theme=\"dark\"]{color-scheme:dark;--bg:#161616;--text:#e6e6e6;--muted:#aaaaaa;--link:#8ab4ff;--border:#555555;--pic-bg:#1f1f1f;--panel:#262626}\
:root[data-theme=\"light\"]{color-scheme:light}\
body{font-family:sans-serif;max-width:1000px;margin:1.5em auto;padding:0 1em;color:var(--text);background:var(--bg)}a{color:var(--link)}\
h1{font-size:1.4em}.score{font-size:2.2em;font-weight:bold}.pics{display:flex;flex-wrap:wrap;gap:8px}\
.pics svg{max-width:100%;height:auto;border:1px solid var(--border)}.pics svg .mv-bg{fill:var(--pic-bg)}.pics svg .mv-ring{stroke:var(--pic-bg)}\
svg{direction:ltr}.flist{padding:0}li.f{margin:0 0 1.6em 0;list-style:none;padding-inline-start:.6em;border-inline-start:6px solid var(--border)}\
li.f p{margin:.3em 0}.n{display:inline-block;min-width:1.6em;text-align:center;border-radius:1em;font-weight:bold;margin-inline-end:.4em}\
.cp{display:flex;flex-wrap:wrap;gap:6px;margin:.4em 0}.cp svg{border:1px solid var(--border);max-width:100%;height:auto}\
.fix{margin:.2em 0}.fix li{margin-bottom:.3em}.to{display:block;color:var(--muted);font-size:.9em}\
.src{margin-top:.5em;font-size:.88em;color:var(--muted);border:1px solid var(--border);background:var(--panel);padding:.2em .6em}\
.src ol{margin:.3em 0;padding-inline-start:1.4em}.src a{word-break:break-all}\
.dim{color:var(--muted);font-size:.9em;overflow-wrap:anywhere}table{border-collapse:collapse}td,th{border:1px solid var(--border);padding:2px 8px;text-align:start}\
.num{text-align:right;font-variant-numeric:tabular-nums}.rid{color:var(--muted);font-size:.8em}\
.dot{display:inline-block;width:.7em;height:.7em;border-radius:50%;margin-inline-end:.4em}";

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
            "li.f.{k}{{border-inline-start-color:{c}}}.n.{k}{{background:{c};color:{ink}}}.dot.{k}{{background:{c}}}"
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

/// The text `id` for the page.
fn te(id: &'static str) -> String {
    esc(t(id))
}

/// The text `id` with its placeholders filled by markup, which the caller has made safe.
fn with_markup(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(&te(id), args)
}

/// `u`, made safe by the caller, as a link that opens in a new tab.
fn link(u: &str) -> String {
    format!("<a href=\"{u}\" target=\"_blank\" rel=\"noopener\">{u}</a>")
}

/// The notes of a page, made safe by the caller, with the address at their end as a link
/// (CamCraftLabs#1505).
pub fn notes(text: &str) -> String {
    match text.rfind("https://") {
        Some(at) => {
            let (before, address) = text.split_at(at);
            format!("{before}{}", link(address))
        }
        None => text.to_string(),
    }
}

/// `3 places`.
fn places(n: usize) -> String {
    tr!(
        one_or(n, "problems.place.one", "problems.place.other"),
        n = n
    )
}

/// The score, the verdict, the setups and the size; a part with an unread face has only the verdict and
/// why there is no more.
fn score(a: &Analysis) -> String {
    let score = format!("<span class=\"score\">{}</span>", f0(a.score));
    let verdict = format!("<strong>{}</strong>", esc(&a.verdict));
    let setups = esc(&a.setups_text);
    let Some([x, y, z]) = a.bbox_size.map(|v| v.map(f1)) else {
        let verdict = groups::capital(&a.verdict);
        return format!(
            "<strong>{}</strong>: {setups}{}",
            esc(&verdict),
            full_stop()
        );
    };
    let args: [(&str, &dyn Display); 6] = [
        ("score", &score),
        ("verdict", &verdict),
        ("setups", &setups),
        ("x", &x),
        ("y", &y),
        ("z", &z),
    ];
    with_markup("page.score", &args)
}

pub fn html(brep: &Brep, a: &Analysis) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"{}\"{}><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<title>{}</title><style>{}</style></head><body>\n",
        language(),
        bidi::dir_attribute(language()),
        esc(&tr!("page.title", file = a.file)),
        css()
    );
    let _ = writeln!(s, "<h1>{}</h1>", esc(&tr!("page.heading", file = a.file)));
    let _ = writeln!(s, "<p>{}</p>", score(a));
    let first = a.rotate.as_ref().map(|t| esc(&t.text));
    let option = a.rotate.as_ref().and_then(|t| t.option()).map(|o| esc(&o));
    // How to rotate the part (CamCraftLabs#1642), and how to check it that way.
    if let Some(rotate) = first {
        let option = option.unwrap_or_default();
        let _ = writeln!(
            s,
            "<p class=\"rotate\"><strong>{rotate}</strong> {option}</p>"
        );
    }
    s.push_str(&crate::other_ways::html(&a.other_ways));
    // The setup plan (CamCraftLabs#336): the faces each setup cuts and how it is held.
    if !a.setup_plan.is_empty() {
        s.push_str("<ul class=\"plan\">");
        let setups = a.setup_plan.iter().zip(&a.hold_ways).zip(&a.setup_hints);
        for ((p, ways), hints) in setups {
            let mut setup = tr!("page.setup", setup = crate::plan::setup_text(p));
            if !ways.is_empty() {
                setup.push(' ');
                setup.push_str(&tr!("holdways.line", ways = crate::holdways::lines(ways)));
            }
            let _ = write!(s, "<li>{}{}</li>", esc(&setup), setup_hints(hints));
        }
        s.push_str("</ul>\n");
    }
    // The tools that are no finding (CamCraftLabs#425): a stock chamfer tool for each chamfer.
    if !a.tools.is_empty() {
        let _ = writeln!(s, "<p>{}</p><ul class=\"tools\">", te("page.tools"));
        for tool in &a.tools {
            let _ = writeln!(s, "<li>{}</li>", esc(&tool.line()));
        }
        s.push_str("</ul>\n");
    }
    // The score table (CamCraftLabs#282): each title links to the card of the rule's first
    // problem below (its id is `f` and the card number).
    s.push_str(&table::html(&a.deductions, |rule| {
        a.groups
            .iter()
            .find(|g| g.rule_id == rule && a.is_group_listed(g))
            .map(|g| format!("f{}", g.id + 1))
    }));
    if a.report.findings.is_empty() {
        clean(&mut s, brep, a);
    } else {
        let _ = writeln!(s, "<h2>{}</h2><div class=\"pics\">", te("page.pictures"));
        for v in [View::Iso, View::IsoBack] {
            // No mark without its card: those that go away when it is rotated are one line.
            s.push_str(&svg_of(brep, a, v, |i| a.is_listed(i)));
        }
        let legend = te("page.pictures.legend");
        let _ = writeln!(s, "</div>\n<p class=\"dim\">{legend}</p>");
        // The problems and their places (CamCraftLabs#263).
        let count = tr!("page.findings.count", problems = a.problems);
        let _ = writeln!(s, "<h2>{}</h2>", esc(&count));
        s.push_str(&not_measured(a));
        if let Some(line) = a.rotate.as_ref().and_then(|t| t.gone_text.as_deref()) {
            let _ = writeln!(s, "<p class=\"gone\">{}</p>", esc(line));
        }
        s.push_str("<ol class=\"flist\">\n");
        let cards = card::cards(brep, a);
        for g in a.groups.iter().filter(|g| a.is_group_listed(g)) {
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
    let notes = notes(&te("page.notes"));
    let _ = writeln!(s, "<p class=\"dim\" id=\"notes\">{notes}</p></body></html>");
    bidi::page(s, language())
}

/// The hints for the work in a setup (CamCraftLabs#1290): the first ones in one line, the rest in
/// a list that is closed until opened.
pub(crate) fn setup_hints(all: &[Hint]) -> String {
    let (first, rest) = hints::split(all);
    let Some(line) = hints::line(first, None) else {
        return String::new();
    };
    let mut out = format!("<p class=\"dim\">{}</p>", esc(&line));
    if !rest.is_empty() {
        let (more, text) = (esc(&hints::more(rest.len())), esc(&hints::text(rest)));
        let _ = write!(
            out,
            "<details class=\"dim\"><summary>{more}</summary>{text}</details>"
        );
    }
    out
}

/// What a check could not measure (CamCraftLabs#1618), one line each.
fn not_measured(a: &Analysis) -> String {
    let line = |x: &String| format!("<p class=\"not-measured\">{}</p>\n", esc(x));
    a.not_measured.iter().map(line).collect()
}

/// A report with no findings (CamCraftLabs#337, docs/decisions/337-clean-report.md): one plain
/// picture of the part labelled "The part" (no dots, so no dot legend and no second corner), the
/// one-line headline, the checks that ran in a closed list, one per line, and "Not checked" as a
/// link to the notes at the end of the page.
fn clean(s: &mut String, brep: &Brep, a: &Analysis) {
    let _ = writeln!(s, "<h2>{}</h2><div class=\"pics\">", te("page.part"));
    s.push_str(&svg(brep, a, View::Iso));
    let _ = write!(
        s,
        "</div>\n<h2>{}</h2>\n<p class=\"clean\"><strong>{}</strong></p>\n{}<details class=\"checks\"><summary>{}</summary><ul>",
        te("page.findings"),
        summary::no_problems(),
        not_measured(a),
        esc(&summary::checks_label(a.checks.len()))
    );
    for c in &a.checks {
        let _ = write!(s, "<li>{}</li>", esc(&groups::capital(c)));
    }
    let link = format!("<a href=\"#notes\">{}</a>", te("page.not_checked.link"));
    let see = with_markup("page.not_checked", &[("notes", &link)]);
    let _ = writeln!(s, "</ul></details>\n<p>{see}</p>");
}

/// One finding card: the title, the two pictures, Where, Measured, Why it matters, the fixes,
/// and the sources last in a section that is closed until opened. A problem in several places
/// (CamCraftLabs#263) is one card `g`, from its first finding `f`: its count after the title, no
/// single Where, and its places listed, collapsed, before the sources. A card with neither a
/// close-up nor a sketch (the mold page, CamCraftLabs#237) has no picture row.
pub fn finding(s: &mut String, g: &Group, f: &Finding, k: &Card, all: &[Finding]) {
    let c = class(f.severity);
    let rest = if g.count > 1 {
        format!(": {}", esc(&places(g.count)))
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
        let _ = write!(s, "<p><strong>{}</strong> {}</p>", te("card.where"), esc(d));
    }
    if let (Some(m), Some(l)) = (&f.why.measured, &f.why.limit) {
        let _ = write!(
            s,
            "<p><strong>{}</strong> {}</p>",
            te("card.measured"),
            esc(&tr!("card.measure", measured = m, limit = l))
        );
    }
    let _ = write!(
        s,
        "<p><strong>{}</strong> {}</p>",
        te("card.why"),
        esc(&f.why.text)
    );
    if f.suggestions.is_empty() {
        if let Some(r) = &f.no_safe_suggestion {
            let none = esc(&tr!("card.no_fix", reason = r));
            let _ = write!(s, "<p><strong>{}</strong> {none}</p>", te("card.fix"));
        }
    } else {
        let label = te("card.fix");
        let _ = write!(
            s,
            "<p class=\"lbl\"><strong>{label}</strong></p><ul class=\"fix\">"
        );
        for g in &f.suggestions {
            let _ = write!(
                s,
                "<li>{}<span class=\"to\">{}</span></li>",
                esc(&g.fix),
                esc(&tr!("card.trade_off", text = g.trade_off))
            );
        }
        s.push_str("</ul>");
    }
    if g.count > 1 {
        let _ = write!(
            s,
            "<details><summary>{}</summary><ol class=\"places\">",
            esc(&places(g.count))
        );
        for p in g.findings.iter().filter_map(|&i| all.get(i)) {
            let _ = write!(s, "<li class=\"p\">{}</li>", esc(&groups::place(p)));
        }
        s.push_str("</ol></details>");
    }
    let _ = write!(
        s,
        "<details class=\"src\"><summary><strong>{}</strong> ({})</summary><ol>",
        te("report.sources"),
        k.sources.len()
    );
    for x in &k.sources {
        s.push_str("<li>");
        s.push_str(&esc(&x.before));
        if let Some(u) = &x.url {
            s.push_str(&link(&esc(u)));
        }
        s.push_str(&esc(&x.after));
        s.push_str("</li>");
    }
    s.push_str("</ol></details></li>\n");
}
