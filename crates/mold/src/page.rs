//! `mold render --page` (CamCraftLabs#237): one self-contained HTML page for a mold check, as
//! machinability's page: the findings marked on the part, a view of the mold pieces of
//! `mold make` for a machine, and the finding cards. No script and no outside request (the page
//! says so in its content security policy), so the part never leaves the computer. It reuses
//! machinability's page style, finding card and grouping (`page.rs`) and its picture
//! (`render.rs`); light or dark follows the reader's system setting, as there.
//! Provenance: our own markup.

use crate::cards;
use crate::catalog::{f1, f2, t, tr};
use crate::check::Check;
use crate::make::Made;
use crate::picture::{self, CAVITY_GREY, KINDS};
use findings::catalog::fill;
use findings::{Finding, bidi};
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::groups;
use machinability::page::{css, finding, notes};
use machinability::render::{View, esc, hex};
use machinability::text::language;
use std::fmt::{Display, Write};

/// The command that plans the mold, as the page shows it.
const MAKE: &str = "<code>mold make</code>";

/// The rule that sizes the block.
const BLOCK_RULE: &str = "MOLD-BLOCK";

/// The text `id` for the page.
fn te(id: &'static str) -> String {
    esc(t(id))
}

/// The text `id` with its placeholders filled by markup, which the caller has made safe.
fn with_markup(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(&te(id), args)
}

/// The page's own style, after machinability's: the edges of the block halves in the text colour,
/// the legend swatches, and the colour of each kind of piece.
fn extra_css() -> String {
    let mut s = String::from(
        ".pics svg .mv-line{stroke:var(--text)}.legend{list-style:none;padding:0}\
.legend li{margin:.2em 0}.sw{display:inline-block;width:1em;height:1em;vertical-align:middle;\
margin-inline-end:.5em;border:1px solid var(--border)}",
    );
    for k in KINDS {
        let c = hex(k.colour.unwrap_or(CAVITY_GREY));
        let _ = write!(s, ".sw.k-{}{{background:{c}}}", k.key);
    }
    s
}

/// The file name only: the page carries no local folder.
pub fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// The process of the check in words.
fn process_name(c: &Check) -> String {
    let Some(cast) = &c.cast else {
        return t("page.injection").into();
    };
    crate::data::processes()
        .ok()
        .and_then(|t| t.rows.get(&cast.process).map(|r| r.name.clone()))
        .unwrap_or_else(|| cast.process.clone())
}

/// The card number of each finding of the check, from the groups of `all` (the check's findings
/// come first in `all`).
pub fn numbers(all: &[Finding], check: &Check) -> Vec<usize> {
    let (_, of) = groups::group(all);
    of.into_iter()
        .take(check.report.findings.len())
        .map(|g| g + 1)
        .collect()
}

/// The page for the part check `c` of `brep`, with the mold `made` from it when a machine was
/// given (its findings then add the shot, clamp, flow and size findings to the check's).
pub fn html(brep: &Brep, c: &Check, made: Option<&Made>) -> String {
    let all = made.map_or(&c.report.findings, |m| &m.report.findings);
    let (groups, _) = groups::group(all);
    let nums = numbers(all, c);
    let name = file_name(&c.file);
    let mut s = String::new();
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"{}\"{}><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<title>{}</title><style>{}{}</style></head><body>\n",
        language(),
        bidi::dir_attribute(language()),
        esc(&tr!("page.title", file = name)),
        css(),
        extra_css()
    );
    let _ = writeln!(s, "<h1>{}</h1>", esc(&tr!("page.heading", file = name)));
    let problems = esc(&groups::summary(&groups));
    let args: [(&str, &dyn Display); 6] = [
        ("process", &esc(&process_name(c))),
        ("pull", &esc(&c.pull_label)),
        ("height", &f2(c.parting)),
        ("material", &esc(&c.material)),
        ("wall", &esc(&crate::shop::wall(c))),
        ("problems", &format!("<strong>{problems}</strong>")),
    ];
    let _ = writeln!(s, "<p>{}</p>", with_markup("page.summary", &args));
    if let Some(r) = &c.parting_raised {
        let _ = writeln!(
            s,
            "<p class=\"dim\">{}</p>",
            esc(&crate::parting::raised_note(r))
        );
    }
    let _ = writeln!(s, "<h2>{}</h2><div class=\"pics\">", te("page.part"));
    for v in [View::Iso, View::IsoBack] {
        s.push_str(&picture::part_svg(brep, c, &nums, v, &name));
    }
    let legend = te("page.part.legend");
    let _ = writeln!(s, "</div>\n<p class=\"dim\">{legend}</p>");
    let _ = writeln!(s, "<h2>{}</h2>", te("page.pieces"));
    match made {
        Some(m) => mold_section(&mut s, brep, m),
        None if c.cast.is_some() => {
            let make = "<code>mold make --process</code>";
            let text = with_markup("page.part_only", &[("make", &make)]);
            let _ = writeln!(s, "<p>{text}</p>");
        }
        None => {
            let ids = crate::data::machines()
                .map(|t| {
                    t.rows
                        .iter()
                        .filter(|(_, r)| r.kind == "machine")
                        .map(|(k, _)| format!("<code>{}</code>", esc(k)))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let option = "<code>--machine</code>";
            let text = with_markup("page.no_machine", &[("option", &option), ("ids", &ids)]);
            let _ = writeln!(s, "<p>{text}</p>");
        }
    }
    if all.is_empty() {
        let (title, none) = (te("page.findings"), te("page.findings.none"));
        let _ = writeln!(s, "<h2>{title}</h2>\n<p>{none}</p>");
    } else {
        let title = with_markup("page.findings.count", &[("problems", &problems)]);
        let _ = writeln!(s, "<h2>{title}</h2>");
    }
    s.push_str("<ol class=\"flist\">\n");
    let mesh = Mesh::from_brep(brep);
    for g in &groups {
        if let Some(f) = g.findings.first().and_then(|&i| all.get(i))
            && let Some(k) = cards::of_group(&mesh, c, g, all)
        {
            finding(&mut s, g, f, &k, all);
        }
    }
    let notes = notes(&with_markup("page.notes", &[("make", &MAKE)]));
    let _ = writeln!(
        s,
        "</ol>\n<p class=\"dim\" id=\"notes\">{notes}</p></body></html>"
    );
    bidi::page(s, language())
}

/// The mold section: what the mold is, the open mold and the view from the top, the legend, the
/// pieces with their sizes and rules, and the notes of `mold make`.
fn mold_section(s: &mut String, brep: &Brep, m: &Made) {
    let p = &m.plan;
    let size = |k: usize| p.block_max[k] - p.block_min[k];
    let args: [(&str, &dyn Display); 9] = [
        ("machine", &format!("<strong>{}</strong>", esc(&p.machine))),
        ("material", &esc(&p.material)),
        ("percent", &f2(p.shrink_pct)),
        ("x", &f1(size(0))),
        ("y", &f1(size(1))),
        ("z", &f1(size(2))),
        ("height", &f2(p.parting)),
        ("n", &p.cuts.len()),
        ("make", &MAKE),
    ];
    let _ = writeln!(s, "<p>{}</p>", with_markup("page.mold", &args));
    s.push_str("<div class=\"pics\">\n");
    s.push_str(&picture::pieces_svg(brep, p, View::Iso, 0.6 * size(2)));
    s.push_str(&picture::pieces_svg(brep, p, View::Top, 0.0));
    let legend = te("page.pieces.legend");
    let _ = write!(
        s,
        "</div>\n<p class=\"dim\">{legend}</p>\n<ul class=\"legend\">"
    );
    for k in KINDS {
        let _ = write!(
            s,
            "<li><span class=\"sw k-{}\"></span>{}</li>",
            k.key,
            esc(k.name())
        );
    }
    let _ = write!(
        s,
        "</ul>\n<table><tr><th>{}</th><th>{}</th><th>{}</th></tr>",
        te("page.piece"),
        te("page.rule"),
        te("page.size")
    );
    let _ = write!(
        s,
        "<tr><td>{}</td><td>{BLOCK_RULE}</td><td>{:.2} x {:.2} x {:.2}</td></tr>",
        te("page.block"),
        size(0),
        size(1),
        size(2)
    );
    for c in &p.cuts {
        let _ = write!(
            s,
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc(&c.piece),
            esc(&c.rule),
            esc(&picture::size(&c.shape))
        );
    }
    s.push_str("</table>\n");
    if !p.notes.is_empty() {
        s.push_str("<ul class=\"notes\">");
        for n in &p.notes {
            let _ = write!(s, "<li>{}</li>", esc(n));
        }
        s.push_str("</ul>\n");
    }
}
