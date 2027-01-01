//! The text and Markdown report of `machinability analyze` (CamCraftLabs#282): a head line, the
//! score table, then one card for each problem (a group of CamCraftLabs#263, `Analysis::groups`),
//! with numbered fixes and their trade-offs, and sources as [n]. `--all` lists every place;
//! `--sources` prints the sources in full. A part with no findings gets the plain summary of
//! CamCraftLabs#261 and the notes it points to. JSON stays the complete analysis.
//! Provenance: our own layout, after the owner's mockup in CamCraftLabs#282.

use crate::analysis::Analysis;
use crate::card;
use crate::groups;
use crate::holdways::plan_lines;
use crate::other_ways;
use crate::table::{self, Paint, points, wrap};
use crate::text::{f0, f1, one_or, t, tr};
use findings::{Finding, Severity};
use std::fmt::Write;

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

/// The problems of the analysis: its groups (CamCraftLabs#263), in their order, without those that a
/// rotated part does not have (CamCraftLabs#1642).
pub fn problems(a: &Analysis) -> Vec<Problem<'_>> {
    a.groups
        .iter()
        .filter(|g| a.is_group_listed(g))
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
    t(match s {
        Severity::Unsafe => "report.heading.unsafe",
        Severity::WillFail => "report.heading.will_fail",
        Severity::Costly => "report.heading.costly",
        Severity::Note => "report.heading.note",
    })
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

/// What follows the title of a problem in several places: `(3 places)`.
fn places_count(n: usize) -> String {
    let id = one_or(n, "problems.place.one", "problems.place.other");
    format!("({})", tr!(id, n = n))
}

/// The first places of a problem in one line, with the option that lists the others.
fn first_places(places: &[String]) -> String {
    let list = places[..places.len().min(PLACES)].join("; ");
    if places.len() > PLACES {
        tr!("report.places.more", list = list)
    } else {
        list
    }
}

/// The head line: the file, its score and the verdict.
fn head_line(a: &Analysis, file: &str) -> String {
    let (score, verdict) = (f0(a.score), &a.verdict);
    if !a.unread.is_empty() {
        return format!("{file}: {verdict}");
    }
    tr!("report.head", file = file, score = score, verdict = verdict)
}

/// "1 setup (from +Z) | 120.0 x 80.0 x 40.0 mm | 56 faces | aluminum-6061 | tool radius 3 mm"
fn facts(a: &Analysis) -> String {
    let (Some(n), Some(size)) = (a.setups, a.bbox_size) else {
        return a.setups_text.clone();
    };
    let sides = a.setup_directions.join(", ");
    let setups = if sides.is_empty() {
        tr!("setups.measure", n = n)
    } else {
        let id = one_or(n, "report.setups.one", "report.setups.other");
        tr!(id, n = n, sides = sides)
    };
    let faces = one_or(a.faces, "report.faces.one", "report.faces.other");
    tr!(
        "report.facts",
        setups = setups,
        x = f1(size[0]),
        y = f1(size[1]),
        z = f1(size[2]),
        faces = tr!(faces, n = a.faces),
        material = a.material,
        radius = points(a.tool_min_radius),
    )
}

fn file_name(a: &Analysis) -> &str {
    std::path::Path::new(&a.file)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&a.file)
}

/// `label` at the start of a line, with spaces up to INDENT and at least one.
fn lead(label: &str) -> String {
    format!("  {label:<w$} ", w = INDENT - 3)
}

/// `text` wrapped after a label of INDENT characters; the first line goes after the label.
fn labelled(s: &mut String, label: &str, text: &str) {
    for (i, l) in wrap(text, TEXT_WIDTH - INDENT).iter().enumerate() {
        if i == 0 {
            let _ = writeln!(s, "{}{l}", lead(label));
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
            let _ = writeln!(s, "{}{mark}{l}", lead(label));
        } else {
            let _ = writeln!(s, "{:hang$}{l}", "");
        }
    }
}

/// A place of a problem: where it is and what differs (`groups::place`), or its number.
fn place(f: &Finding, i: usize) -> String {
    let p = groups::place(f);
    if p.is_empty() {
        tr!("report.place", n = i + 1)
    } else {
        p
    }
}

/// The text report of `machinability analyze --format text`.
pub fn text(a: &Analysis, o: Options) -> String {
    let p = o.paint;
    let mut s = String::new();
    let _ = writeln!(s, "{}", head_line(a, &p.bold(file_name(a))));
    s += &a.rotate_lines(|l| wrap(l, TEXT_WIDTH).join("\n"), "\n");
    let _ = writeln!(s, "{}", facts(a));
    s += &other_ways::paragraphs(&a.other_ways, TEXT_WIDTH);
    for line in plan_lines(&a.setup_plan, &a.hold_ways, &a.setup_hints, o.all) {
        let _ = writeln!(s, "  {line}");
    }
    let tools = a.tools.iter().map(|t| t.line());
    tools.for_each(|l| labelled(&mut s, t("report.tool"), &l));
    let _ = writeln!(s);
    let score = table::text(&a.deductions, p);
    if !score.is_empty() {
        let _ = writeln!(s, "{score}");
    }
    let list = problems(a);
    s += &a.gone_line(str::to_string);
    if a.groups.is_empty() {
        let _ = writeln!(s, "{}\n{}", a.summary, t("report.notes"));
    } else if !a.not_measured.is_empty() {
        let _ = writeln!(s, "{}\n", a.not_measured.join("\n"));
    }
    let mut src = Sources::default();
    for (n, pr) in list.iter().enumerate() {
        let f = pr.first;
        let (title, rest) = card::title(f);
        let what = if pr.places.len() > 1 {
            places_count(pr.places.len())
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
                "{}{m}   {} {}",
                lead(t("card.measured")),
                t("report.limit"),
                f.why.limit.as_deref().unwrap_or("-")
            );
        }
        if pr.places.len() == 1 {
            if let Some(d) = &f.location.detail {
                labelled(&mut s, t("card.where"), d);
            }
        } else if o.all {
            for (i, g) in pr.places.iter().enumerate() {
                let label = if i == 0 { t("card.where") } else { "" };
                item(&mut s, label, i + 1, &place(g, i));
            }
        } else {
            let places = pr.places.iter().enumerate();
            let places: Vec<String> = places.map(|(i, g)| place(g, i)).collect();
            labelled(&mut s, t("card.where"), &first_places(&places));
        }
        labelled(&mut s, t("report.why"), &f.why.text);
        for (i, g) in f.suggestions.iter().enumerate() {
            let label = if i == 0 { t("card.fix") } else { "" };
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
            labelled(&mut s, t("card.fix"), &tr!("report.no_fix", reason = no));
        }
        let ns = src.numbers(f);
        if !ns.is_empty() {
            let hint = if o.sources {
                ""
            } else {
                t("report.sources.hint")
            };
            let line = format!("{}{}   {hint}", lead(t("report.sources.label")), refs(&ns));
            let _ = writeln!(s, "{}", line.trim_end());
        }
        s.push('\n');
    }
    if o.sources && !src.0.is_empty() {
        let _ = writeln!(s, "{}", p.bold(t("report.sources")));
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
    let _ = writeln!(s, "## {}\n", head_line(a, &md(file_name(a))));
    s += &a.rotate_lines(md, "\n\n");
    let _ = writeln!(s, "{}\n", md(&facts(a)));
    s += &other_ways::markdown(&a.other_ways, &md);
    for line in plan_lines(&a.setup_plan, &a.hold_ways, &a.setup_hints, o.all) {
        let _ = writeln!(s, "- {}", md(&line));
    }
    s += &crate::chamfers::tool_lines(&a.tools, &format!("- {} ", t("report.tool")), &md);
    if !a.setup_plan.is_empty() || !a.tools.is_empty() {
        let _ = writeln!(s);
    }
    let score = table::markdown(&a.deductions);
    if !score.is_empty() {
        let _ = writeln!(s, "{score}");
    }
    let list = problems(a);
    s += &a.gone_line(md);
    if a.groups.is_empty() {
        let _ = writeln!(s, "{}\n\n{}", md(&a.summary), md(t("report.notes")));
    } else if !a.not_measured.is_empty() {
        let _ = writeln!(s, "{}\n", md(&a.not_measured.join("\n\n")));
    }
    let mut src = Sources::default();
    for (n, pr) in list.iter().enumerate() {
        let f = pr.first;
        let (title, rest) = card::title(f);
        let what = if pr.places.len() > 1 {
            places_count(pr.places.len())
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
                "- **{}** {}   **{}** {}",
                t("card.measured"),
                md(m),
                t("report.limit"),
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
                let _ = writeln!(s, "- **{}** {}", t("card.where"), places[0]);
            }
        } else if o.all {
            let _ = writeln!(s, "- **{}**", t("card.where"));
            for (i, x) in places.iter().enumerate() {
                let _ = writeln!(s, "  {}. {x}", i + 1);
            }
        } else {
            let _ = writeln!(s, "- **{}** {}", t("card.where"), first_places(&places));
        }
        let _ = writeln!(s, "- **{}** {}", t("report.why"), md(&f.why.text));
        if !f.suggestions.is_empty() {
            let _ = writeln!(s, "- **{}**", t("card.fix"));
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
            let none = tr!("report.no_fix", reason = md(no));
            let _ = writeln!(s, "- **{}** {none}", t("card.fix"));
        }
        let ns = src.numbers(f);
        if !ns.is_empty() {
            let _ = writeln!(s, "- **{}** {}", t("report.sources.label"), refs(&ns));
        }
        s.push('\n');
    }
    if o.sources && !src.0.is_empty() {
        let _ = writeln!(s, "### {}\n", t("report.sources"));
        for (i, x) in src.0.iter().enumerate() {
            let _ = writeln!(s, "{}. {}", i + 1, md(x));
        }
    }
    s
}
