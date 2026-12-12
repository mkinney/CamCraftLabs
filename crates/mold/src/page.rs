//! `mold render --page` (CamCraftLabs#237): one self-contained HTML page for a mold check, as
//! machinability's page: the findings marked on the part, a view of the mold pieces of
//! `mold make` for a machine, and the finding cards. No script and no outside request (the page
//! says so in its content security policy), so the part never leaves the computer. It reuses
//! machinability's page style, finding card and grouping (`page.rs`) and its picture
//! (`render.rs`); light or dark follows the reader's system setting, as there.
//! Provenance: our own markup.

use crate::cards;
use crate::check::Check;
use crate::make::Made;
use crate::picture::{self, CAVITY_GREY, KINDS};
use findings::Finding;
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::groups;
use machinability::page::{css, finding};
use machinability::render::{View, esc, hex};
use std::fmt::Write;

/// The page's own style, after machinability's: the edges of the block halves in the text colour,
/// the legend swatches, and the colour of each kind of piece.
fn extra_css() -> String {
    let mut s = String::from(
        ".pics svg .mv-line{stroke:var(--text)}.legend{list-style:none;padding:0}\
.legend li{margin:.2em 0}.sw{display:inline-block;width:1em;height:1em;vertical-align:middle;\
margin-right:.5em;border:1px solid var(--border)}",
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
        return "Injection molding".into();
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
    let name = esc(&file_name(&c.file));
    let mut s = String::new();
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<title>mold: {name}</title><style>{}{}</style></head><body>\n",
        css(),
        extra_css()
    );
    let _ = writeln!(s, "<h1>Mold check of {name}</h1>");
    let wall = c
        .nominal_wall
        .map_or_else(|| "not measured".into(), |t| format!("{t:.2} mm"));
    let _ = writeln!(
        s,
        "<p>{} along the pull {}, flat parting plane at {:.2} mm, material {}, nominal wall {}: <strong>{}</strong>.</p>",
        esc(&process_name(c)),
        esc(&c.pull_label),
        c.parting,
        esc(&c.material),
        esc(&wall),
        esc(&groups::summary(&groups))
    );
    s.push_str("<h2>The part</h2><div class=\"pics\">\n");
    for v in [View::Iso, View::IsoBack] {
        s.push_str(&picture::part_svg(brep, c, &nums, v, &file_name(&c.file)));
    }
    s.push_str("</div>\n<p class=\"dim\">A numbered dot is a place of the problem below with that number; the marked faces are coloured by severity. The second picture is the other corner, for faces the first one hides. The pull points up in both.</p>\n");
    s.push_str("<h2>Mold pieces</h2>\n");
    match made {
        Some(m) => mold_section(&mut s, brep, m),
        None if c.cast.is_some() => s.push_str(
            "<p>This page checks the part only. <code>mold make --process</code> plans the mold with its sprue, feeders and vents.</p>\n",
        ),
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
            let _ = writeln!(
                s,
                "<p>No machine was given, so no mold is drawn. Add <code>--machine</code> with one of {ids}: the mold is sized for the machine's nozzle, shot and clamp, and there is no default machine.</p>"
            );
        }
    }
    if all.is_empty() {
        s.push_str("<h2>Findings</h2>\n<p>No findings.</p>\n");
    } else {
        let _ = writeln!(s, "<h2>Findings: {}</h2>", esc(&groups::summary(&groups)));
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
    s.push_str("</ol>\n<p class=\"dim\" id=\"notes\">Notes: a screen by samples on a mesh, not a proof. Limits are rules of the rule table, each with its source. What is not checked: docs/mold.md, section Limits of the geometry. The mold is a plan: <code>mold make</code> writes it as a SolidCraft command script.</p></body></html>\n");
    s
}

/// The mold section: what the mold is, the open mold and the view from the top, the legend, the
/// pieces with their sizes and rules, and the notes of `mold make`.
fn mold_section(s: &mut String, brep: &Brep, m: &Made) {
    let p = &m.plan;
    let size = |k: usize| p.block_max[k] - p.block_min[k];
    let _ = writeln!(
        s,
        "<p>A two-plate mold for the <strong>{}</strong> in {}: the part scaled by {:.2} % shrinkage, a block {:.1} x {:.1} x {:.1} mm split at the parting plane (Z {:.2} mm) into the fixed half (below, with the sprue) and the moving half (above, with the ejector pins), {} cuts. <code>mold make</code> writes it as a SolidCraft command script.</p>",
        esc(&p.machine),
        esc(&p.material),
        p.shrink_pct,
        size(0),
        size(1),
        size(2),
        p.parting,
        p.cuts.len()
    );
    s.push_str("<div class=\"pics\">\n");
    s.push_str(&picture::pieces_svg(brep, p, View::Iso, 0.6 * size(2)));
    s.push_str(&picture::pieces_svg(brep, p, View::Top, 0.0));
    s.push_str("</div>\n<p class=\"dim\">First picture: the mold opened, the moving half lifted off the fixed half. Second: the closed mold seen from the top. The block halves are drawn as edges only, so the cuts inside them show.</p>\n<ul class=\"legend\">");
    for k in KINDS {
        let _ = write!(
            s,
            "<li><span class=\"sw k-{}\"></span>{}</li>",
            k.key,
            esc(k.name)
        );
    }
    s.push_str("</ul>\n<table><tr><th>Piece</th><th>Rule</th><th>Size, mm</th></tr>");
    let _ = write!(
        s,
        "<tr><td>Block (two halves)</td><td>MOLD-BLOCK</td><td>{:.2} x {:.2} x {:.2}</td></tr>",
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
