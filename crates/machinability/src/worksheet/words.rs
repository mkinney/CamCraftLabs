//! The Make it page as plain text (CamCraftLabs#1295), for a terminal and for the plugin's panel:
//! each heading, its lines, and with `why` the reason and the source under each line.
//! Provenance: our own layout.

use super::{Line, Section, Sheet};
use crate::text::{t, tr};

/// The line with its number: `3. Drill the holes`.
pub fn numbered(l: &Line) -> String {
    match l.step {
        Some(n) => format!("{n}. {}", l.text),
        None => l.text.clone(),
    }
}

/// The why of a line, with the source behind it.
pub fn why(l: &Line) -> String {
    match &l.source {
        Some(s) => tr!("worksheet.why.source", why = l.why, source = s),
        None => l.why.clone(),
    }
}

fn heading(out: &mut String, s: &Section) {
    out.push('\n');
    out.push_str(&s.title);
    out.push('\n');
}

/// The page as text; `reasons` adds the why of each line.
pub fn text(sheet: &Sheet, reasons: bool) -> String {
    let mut out = tr!("worksheet.heading", file = sheet.file);
    out.push('\n');
    for s in &sheet.sections {
        heading(&mut out, s);
        for l in &s.lines {
            out.push_str(&format!("  {}\n", numbered(l)));
            if reasons {
                out.push_str(&format!("     {} {}\n", t("worksheet.why"), why(l)));
            }
        }
    }
    if !reasons {
        out.push_str(&format!("\n{}\n", t("worksheet.why.option")));
    }
    out
}
