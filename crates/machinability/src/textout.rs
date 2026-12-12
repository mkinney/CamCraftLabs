//! The text and Markdown report of `machinability analyze` (CamCraftLabs#282): a head line, the
//! score table, then one card for each problem (a group of CamCraftLabs#263, `Analysis::groups`),
//! with numbered fixes and their trade-offs, and sources as [n]. `--all` lists every place;
//! `--sources` prints the sources in full. A part with no findings gets the plain summary of
//! CamCraftLabs#261 and the notes it points to. JSON stays the complete analysis.
//! Provenance: our own layout, after the owner's mockup in CamCraftLabs#282.

use crate::analysis::Analysis;
use crate::groups;
use crate::table::{self, Paint, points, wrap};
use findings::{Finding, Severity};
use std::fmt::Write;

/// The notes that the summary's "Not checked: see the notes below" points to, for the CLI.
pub const NOTES: &str = "Notes: the checks are a screen by point probes on a mesh, not a proof, and the limits are rules of thumb that are settings. What is not checked: docs/machinability.md, section Limits.";

/// The width of a card heading before its number, and of a wrapped text line.
const HEAD_WIDTH: usize = 70;
const TEXT_WIDTH: usize = 96;
/// The places shown on a card without `--all`.
const PLACES: usize = 3;
/// The indent of the text after a label ("  Measured: ").
const INDENT: usize = 12;

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// List every place of a problem.
    pub all: bool,
    /// Print the sources in full at the end.
    pub sources: bool,
    pub paint: Paint,
}

/// One problem: the first finding of a group and all its places.
pub struct Problem<'a> {
    pub first: &'a Finding,
    pub places: Vec<&'a Finding>,
}

/// The problems of the analysis: its groups (CamCraftLabs#263), in their order.
pub fn problems(a: &Analysis) -> Vec<Problem<'_>> {
    a.groups
        .iter()
        .filter_map(|g| {
            let places: Vec<&Finding> = g
                .findings
                .iter()
                .filter_map(|&i| a.report.findings.get(i))
                .collect();
            Some(Problem {
                first: places.first().copied()?,
                places,
            })
        })
        .collect()
}

/// The heading word of a severity, as in the mockup.
pub fn heading(s: Severity) -> &'static str {
    match s {
        Severity::Unsafe => "UNSAFE",
        Severity::WillFail => "CANNOT BE MADE",
        Severity::Costly => "COSTLY",
        Severity::Note => "NOTE",
    }
}

/// The rule title and the rest of a finding's `what` ("Deep hole: D3.00, 15.0 mm deep").
fn title_rest(f: &Finding) -> (&str, &str) {
    f.what.split_once(": ").unwrap_or((f.what.as_str(), ""))
}

/// The sources of the report, numbered from 1 in the order they first appear.
#[derive(Default)]
struct Sources(Vec<String>);

impl Sources {
    /// The numbers of the sources of a finding (its document, split at "; ").
    fn numbers(&mut self, f: &Finding) -> Vec<usize> {
        let Some(doc) = &f.why.source.document else {
            return Vec::new();
        };
        doc.split("; ")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| match self.0.iter().position(|x| x == s) {
                Some(i) => i + 1,
                None => {
                    self.0.push(s.to_string());
                    self.0.len()
                }
            })
            .collect()
    }
}

fn refs(n: &[usize]) -> String {
    n.iter()
        .map(|i| format!("[{i}]"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// "1 setup (from +Z) | 120.0 x 80.0 x 40.0 mm | 56 faces | aluminum-6061 | tool radius 3 mm"
fn facts(a: &Analysis) -> String {
    let dirs = a.setup_directions.join(", ");
    format!(
        "{}{} | {:.1} x {:.1} x {:.1} mm | {} | {} | tool radius {} mm",
        plural(a.setups, "setup"),
        if dirs.is_empty() {
            String::new()
        } else {
            format!(" (from {dirs})")
        },
        a.bbox_size[0],
        a.bbox_size[1],
        a.bbox_size[2],
        plural(a.faces, "face"),
        a.material,
        points(a.tool_min_radius)
    )
}

/// The setup plan, one line per setup (CamCraftLabs#336): `  setup top: cuts face 0; held in a
/// vise on faces 1 and 3`.
fn plan_lines(a: &Analysis) -> Vec<String> {
    a.setup_plan
        .iter()
        .map(|p| format!("  setup {}", crate::plan::setup_text(p)))
        .collect()
}

fn file_name(a: &Analysis) -> &str {
    std::path::Path::new(&a.file)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&a.file)
}

/// `text` wrapped after a label of INDENT characters; the first line goes after the label.
fn labelled(s: &mut String, label: &str, text: &str) {
    for (i, l) in wrap(text, TEXT_WIDTH - INDENT).iter().enumerate() {
        if i == 0 {
            let _ = writeln!(s, "  {:<w$}{l}", label, w = INDENT - 2);
        } else {
            let _ = writeln!(s, "{:INDENT$}{l}", "");
        }
    }
}

/// A numbered item after a label ("Fix:      2. text"); wrapped lines hang under the text.
fn item(s: &mut String, label: &str, n: usize, text: &str) {
    let mark = format!("{n}. ");
    let hang = INDENT + mark.len();
    for (i, l) in wrap(text, TEXT_WIDTH - hang).iter().enumerate() {
        if i == 0 {
            let _ = writeln!(s, "  {:<w$}{mark}{l}", label, w = INDENT - 2);
        } else {
            let _ = writeln!(s, "{:hang$}{l}", "");
        }
    }
}

/// A place of a problem: where it is and what differs (`groups::place`), or its number.
fn place(f: &Finding, i: usize) -> String {
    let p = groups::place(f);
    if p.is_empty() {
        format!("place {}", i + 1)
    } else {
        p
    }
}

/// The text report of `machinability analyze --format text`.
pub fn text(a: &Analysis, o: Options) -> String {
    let p = o.paint;
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{}  -  score {:.0} of 100 ({})",
        p.bold(file_name(a)),
        a.score,
        a.verdict
    );
    let _ = writeln!(s, "{}", facts(a));
    for line in plan_lines(a) {
        let _ = writeln!(s, "{line}");
    }
    let tools = a.tools.iter().map(|t| t.line());
    tools.for_each(|l| labelled(&mut s, "Tool:", &l));
    let _ = writeln!(s);
    let t = table::text(&a.deductions, p);
    if !t.is_empty() {
        let _ = writeln!(s, "{t}");
    }
    let list = problems(a);
    if list.is_empty() {
        let _ = writeln!(s, "{}\n{NOTES}", a.summary);
    }
    let mut src = Sources::default();
    for (n, pr) in list.iter().enumerate() {
        let f = pr.first;
        let (title, rest) = title_rest(f);
        let what = if pr.places.len() > 1 {
            format!("({} places)", pr.places.len())
        } else {
            rest.to_string()
        };
        let head = heading(f.severity);
        let plain = format!("{head}  {title}  {what}");
        let pad = HEAD_WIDTH.saturating_sub(plain.chars().count()).max(1);
        let _ = writeln!(
            s,
            "{}  {}  {what}{:pad$}[{}]",
            p.head(f.severity, head),
            p.bold(title),
            "",
            n + 1
        );
        if let Some(m) = &f.why.measured {
            let _ = writeln!(
                s,
                "  Measured: {m}   Limit: {}",
                f.why.limit.as_deref().unwrap_or("-")
            );
        }
        if pr.places.len() == 1 {
            if let Some(d) = &f.location.detail {
                labelled(&mut s, "Where:", d);
            }
        } else if o.all {
            for (i, g) in pr.places.iter().enumerate() {
                let label = if i == 0 { "Where:" } else { "" };
                item(&mut s, label, i + 1, &place(g, i));
            }
        } else {
            let shown: Vec<String> = pr
                .places
                .iter()
                .take(PLACES)
                .enumerate()
                .map(|(i, g)| place(g, i))
                .collect();
            let more = if pr.places.len() > PLACES {
                "; ... (--all to list)"
            } else {
                ""
            };
            labelled(&mut s, "Where:", &format!("{}{more}", shown.join("; ")));
        }
        labelled(&mut s, "Why:", &f.why.text);
        for (i, g) in f.suggestions.iter().enumerate() {
            let label = if i == 0 { "Fix:" } else { "" };
            item(&mut s, label, i + 1, &g.fix);
            // The trade-off under its fix, as in the mockup: "- " three places in.
            for (k, l) in wrap(&g.trade_off, TEXT_WIDTH - INDENT - 5)
                .iter()
                .enumerate()
            {
                let dash = if k == 0 { "- " } else { "  " };
                let _ = writeln!(s, "{:w$}{dash}{l}", "", w = INDENT + 3);
            }
        }
        if f.suggestions.is_empty()
            && let Some(no) = &f.no_safe_suggestion
        {
            labelled(&mut s, "Fix:", &format!("none safe: {no}"));
        }
        let ns = src.numbers(f);
        if !ns.is_empty() {
            let hint = if o.sources {
                ""
            } else {
                "   (--sources to print them)"
            };
            let _ = writeln!(s, "  Sources:  {}{hint}", refs(&ns));
        }
        s.push('\n');
    }
    if o.sources && !src.0.is_empty() {
        let _ = writeln!(s, "{}", p.bold("Sources"));
        for (i, x) in src.0.iter().enumerate() {
            let _ = writeln!(s, "  [{}] {x}", i + 1);
        }
    }
    s
}

/// The Markdown report of `machinability analyze --format markdown`: the same layout.
pub fn markdown(a: &Analysis, o: Options) -> String {
    let md = |t: &str| t.replace('|', "\\|").replace('*', "\\*");
    let mut s = String::new();
    let _ = writeln!(
        s,
        "## {}  -  score {:.0} of 100 ({})\n\n{}\n",
        md(file_name(a)),
        a.score,
        a.verdict,
        md(&facts(a))
    );
    for line in plan_lines(a) {
        let _ = writeln!(s, "- {}", md(line.trim_start()));
    }
    s += &crate::chamfers::tool_lines(&a.tools, "- Tool: ", &md);
    if !a.setup_plan.is_empty() || !a.tools.is_empty() {
        let _ = writeln!(s);
    }
    let t = table::markdown(&a.deductions);
    if !t.is_empty() {
        let _ = writeln!(s, "{t}");
    }
    let list = problems(a);
    if list.is_empty() {
        let _ = writeln!(s, "{}\n\n{}", md(&a.summary), md(NOTES));
    }
    let mut src = Sources::default();
    for (n, pr) in list.iter().enumerate() {
        let f = pr.first;
        let (title, rest) = title_rest(f);
        let what = if pr.places.len() > 1 {
            format!("({} places)", pr.places.len())
        } else {
            md(rest)
        };
        let _ = writeln!(
            s,
            "### {} {}  {what}  [{}]\n",
            heading(f.severity),
            md(title),
            n + 1
        );
        if let Some(m) = &f.why.measured {
            let _ = writeln!(
                s,
                "- **Measured:** {}   **Limit:** {}",
                md(m),
                md(f.why.limit.as_deref().unwrap_or("-"))
            );
        }
        let places: Vec<String> = pr
            .places
            .iter()
            .enumerate()
            .map(|(i, g)| md(&place(g, i)))
            .collect();
        if pr.places.len() == 1 {
            if f.location.detail.is_some() {
                let _ = writeln!(s, "- **Where:** {}", places[0]);
            }
        } else if o.all {
            s.push_str("- **Where:**\n");
            for (i, x) in places.iter().enumerate() {
                let _ = writeln!(s, "  {}. {x}", i + 1);
            }
        } else {
            let more = if places.len() > PLACES {
                "; ... (--all to list)"
            } else {
                ""
            };
            let _ = writeln!(
                s,
                "- **Where:** {}{more}",
                places[..places.len().min(PLACES)].join("; ")
            );
        }
        let _ = writeln!(s, "- **Why:** {}", md(&f.why.text));
        if !f.suggestions.is_empty() {
            s.push_str("- **Fix:**\n");
            for (i, g) in f.suggestions.iter().enumerate() {
                let _ = writeln!(
                    s,
                    "  {}. {}\n     - {}",
                    i + 1,
                    md(&g.fix),
                    md(&g.trade_off)
                );
            }
        } else if let Some(no) = &f.no_safe_suggestion {
            let _ = writeln!(s, "- **Fix:** none safe: {}", md(no));
        }
        let ns = src.numbers(f);
        if !ns.is_empty() {
            let _ = writeln!(s, "- **Sources:** {}", refs(&ns));
        }
        s.push('\n');
    }
    if o.sources && !src.0.is_empty() {
        s.push_str("### Sources\n\n");
        for (i, x) in src.0.iter().enumerate() {
            let _ = writeln!(s, "{}. {}", i + 1, md(x));
        }
    }
    s
}
