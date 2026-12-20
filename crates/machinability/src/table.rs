//! The score table of an analysis (CamCraftLabs#282): a severity dot, the rule title, the short
//! rule id, the findings and the points off right-aligned, and a Total row with the cap. Shared by
//! the CLI text and Markdown output and the HTML page (`render --page`); the HTML page also keeps
//! the problems of each rule (CamCraftLabs#263) and calls the findings its places.
//! Provenance: our own layout, after the owner's mockup in CamCraftLabs#282.

use crate::analysis::Deduction;
use crate::render::esc;
use crate::text::{t, tr};
use findings::Severity;
use std::ffi::OsStr;
use std::fmt::Write;

/// The score starts at 100: points off past 100 do not lower it further.
pub const CAP: f64 = 100.0;
/// The widest rule title of the text table; a longer title wraps onto the next line.
const TITLE_WIDTH: usize = 29;
const DOT: &str = "\u{25cf}";
const LINE: &str = "\u{2500}";

/// Points as a whole number when they are whole ("8", "50"), else with one decimal ("31.3").
/// Rounded half up at the tenth first, as the page does (web/list.js), so both show one number.
pub fn points(p: f64) -> String {
    let s = format!("{:.1}", (p * 10.0).round() / 10.0);
    match s.strip_suffix(".0") {
        Some("-0") => "0".into(),
        Some(whole) => whole.into(),
        None => s,
    }
}

/// The rule id without the tool prefix: "SHARP-CORNER" for "MACH-SHARP-CORNER".
pub fn short_id(id: &str) -> &str {
    id.strip_prefix("MACH-").unwrap_or(id)
}

/// The Total row: all problems, all findings (places) and all points off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Total {
    pub problems: usize,
    pub findings: usize,
    pub points: f64,
}

impl Total {
    pub fn of(d: &[Deduction]) -> Total {
        Total {
            problems: d.iter().map(|x| x.problems).sum(),
            findings: d.iter().map(|x| x.count).sum(),
            points: d.iter().map(|x| x.points).sum(),
        }
    }

    /// More points off than the score has: the score stops at 0.
    pub fn capped(&self) -> bool {
        self.points > CAP
    }

    /// "147 (capped at 100)", or "42".
    pub fn points_text(&self) -> String {
        if self.capped() {
            format!("{} {}", points(self.points), capped_at())
        } else {
            points(self.points)
        }
    }
}

/// `(capped at 100)`.
fn capped_at() -> String {
    tr!("table.capped", cap = points(CAP))
}

/// Terminal colour: on for a terminal only, never when piped or when `NO_COLOR` is set
/// (https://no-color.org: any value that is not empty).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Paint(pub bool);

impl Paint {
    pub fn wanted(is_terminal: bool, no_color: Option<&OsStr>) -> bool {
        is_terminal && no_color.is_none_or(OsStr::is_empty)
    }

    fn code(s: Severity) -> &'static str {
        match s {
            Severity::Unsafe => "35",
            Severity::WillFail => "31",
            Severity::Costly => "33",
            Severity::Note => "34",
        }
    }

    /// `t` in the colour of the severity.
    pub fn sev(self, s: Severity, t: &str) -> String {
        if self.0 {
            format!("\x1b[{}m{t}\x1b[0m", Self::code(s))
        } else {
            t.into()
        }
    }

    /// A heading: bold, in the colour of the severity.
    pub fn head(self, s: Severity, t: &str) -> String {
        if self.0 {
            format!("\x1b[1;{}m{t}\x1b[0m", Self::code(s))
        } else {
            t.into()
        }
    }

    pub fn bold(self, t: &str) -> String {
        if self.0 {
            format!("\x1b[1m{t}\x1b[0m")
        } else {
            t.into()
        }
    }
}

/// Words of `t` in lines of at most `width` characters; a longer word has a line of its own.
pub fn wrap(t: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in t.split_whitespace() {
        match out.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// The text table, as in the mockup of CamCraftLabs#282. Empty when nothing was taken off.
pub fn text(d: &[Deduction], paint: Paint) -> String {
    if d.is_empty() {
        return String::new();
    }
    let tw = d
        .iter()
        .map(|x| x.title.chars().count())
        .max()
        .unwrap_or(0)
        .min(TITLE_WIDTH);
    let iw = d
        .iter()
        .map(|x| short_id(&x.rule_id).chars().count())
        .max()
        .unwrap_or(0);
    // The dot and its space, the title, a space and the id.
    let rw = 2 + tw + 1 + iw;
    let mut s = String::new();
    // The number columns are as wide as their headings.
    let (findings, off) = (t("table.findings"), t("table.points_off"));
    let (fw, pw) = (findings.chars().count(), off.chars().count());
    let _ = writeln!(s, "  {:<rw$}  {findings:>fw$}  {off:>pw$}", t("table.rule"));
    for x in d {
        let lines = wrap(&x.title, tw);
        let _ = writeln!(
            s,
            "  {} {:<tw$} {:<iw$}  {:>fw$}  {:>pw$}",
            paint.sev(x.severity, DOT),
            lines[0],
            short_id(&x.rule_id),
            x.count,
            points(x.points)
        );
        for l in &lines[1..] {
            let _ = writeln!(s, "    {l}");
        }
    }
    let total = Total::of(d);
    let _ = writeln!(s, "  {:<rw$}  {}  {}", "", LINE.repeat(fw), LINE.repeat(pw));
    // The padding is counted on the plain word: colour codes take no room on the screen.
    let word = t("table.total");
    let _ = writeln!(
        s,
        "  {}{}  {:>fw$}  {:>pw$}{}",
        paint.bold(word),
        " ".repeat(rw.saturating_sub(word.chars().count())),
        total.findings,
        points(total.points),
        if total.capped() {
            format!(" {}", capped_at())
        } else {
            String::new()
        }
    );
    s
}

/// The Markdown table: the same columns, numbers right-aligned.
pub fn markdown(d: &[Deduction]) -> String {
    if d.is_empty() {
        return String::new();
    }
    let cell = |t: &str| t.replace('|', "\\|");
    let mut s = format!(
        "| {} | {} | {} | {} |\n|:--|:--|--:|--:|\n",
        t("table.rule"),
        t("table.id"),
        t("table.findings"),
        t("table.points_off")
    );
    for x in d {
        let _ = writeln!(
            s,
            "| {DOT} {} | `{}` | {} | {} |",
            cell(&x.title),
            short_id(&x.rule_id),
            x.count,
            points(x.points)
        );
    }
    let total = Total::of(d);
    let _ = writeln!(
        s,
        "| **{}** | | **{}** | **{}** |",
        t("table.total"),
        total.findings,
        total.points_text()
    );
    s
}

/// The HTML table of the static page. `link(rule)`: the id of the element that the rule's title
/// links to (its first finding), or None for no link.
pub fn html(d: &[Deduction], link: impl Fn(&str) -> Option<String>) -> String {
    if d.is_empty() {
        return String::new();
    }
    let mut s = format!(
        "<table class=\"deductions\"><thead><tr><th>{}</th><th class=\"num\">{}</th><th class=\"num\">{}</th><th class=\"num\">{}</th></tr></thead><tbody>",
        esc(t("table.rule")),
        esc(t("table.problems")),
        esc(t("table.places")),
        esc(t("table.points_off"))
    );
    for x in d {
        let title = esc(&x.title);
        let title = match link(&x.rule_id) {
            Some(id) => format!("<a href=\"#{}\">{title}</a>", esc(&id)),
            None => title,
        };
        let _ = write!(
            s,
            "<tr><td><span class=\"dot {}\" title=\"{}\"></span>{title} <span class=\"rid\">{}</span></td><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>",
            crate::page::class(x.severity),
            x.severity.label(),
            esc(&x.rule_id),
            x.problems,
            x.count,
            points(x.points)
        );
    }
    let total = Total::of(d);
    let _ = writeln!(
        s,
        "</tbody><tfoot><tr><th>{}</th><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr></tfoot></table>",
        esc(t("table.total")),
        total.problems,
        total.findings,
        esc(&total.points_text())
    );
    s
}
