//! The panel's findings list (CamCraftLabs#309): one row per rule with its title, places and
//! points, sorted by points (the deductions of the page), under it one row per problem (the
//! groups of CamCraftLabs#263) with the page's severity words, and under an opened problem one
//! row per place. A click on a problem opens it; a click on a rule shows only that rule's
//! findings, until **Show all**. SolidCraft 0.60.2 tables indent a row by its `indent` cell.
//! The list is kept in the work folder (`model_file`) so that a click can draw it again without
//! rating the design again.
//! Provenance: our own layout of the machinability crate's groups and deductions.

use crate::panel::{self, WIDTH, rows_of, severity_id, severity_word, short_place};
use crate::report::Cell;
use machinability::Analysis;
use serde::{Deserialize, Serialize};

/// The rule the panel's fix buttons can round (CamCraftLabs#264).
pub const FIXABLE: &str = machinability::fix::SHARP_CORNER;
/// The list's one row when the rating found nothing (the wording of the CamCraftLabs#309
/// comment <https://github.com/mkinney/CamCraftLabs/issues/309#issuecomment-7604506292>).
pub const NONE_FOUND: &str = "No problems found: this part is easy to make on a 3-axis mill.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub id: String,
    pub severity: String,
    pub count: usize,
    pub measured: Option<String>,
    pub places: Vec<Place>,
    /// The finding numbers (from 1) of the problem: exactly the group of CamCraftLabs#263, so
    /// that a fix of the problem rounds the places its row counts and no others.
    #[serde(default)]
    pub findings: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub rule_id: String,
    pub title: String,
    pub count: usize,
    pub points: f64,
    pub problems: Vec<Problem>,
}

/// What the list shows, the fix radius of the rating's settings and the rating's rows above the
/// list (panel::rating_lines).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub rules: Vec<Rule>,
    pub radius: f64,
    #[serde(default)]
    pub rating: Vec<String>,
    /// What the hole and radius buttons do on each finding that has them (CamCraftLabs#312).
    #[serde(default)]
    pub fixes: Vec<FixLines>,
}

/// The hole and radius fixes of one finding (number from 1), one line each: what the button
/// does, or why it cannot here (fixmore::fix_lines).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixLines {
    pub finding: usize,
    pub lines: Vec<String>,
}

/// What the work folder keeps of a design's panel (`model_file`): the list, what is open in it,
/// the row clicked last and the status line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub model: Model,
    #[serde(default)]
    pub view: View,
    #[serde(default)]
    pub chosen: Option<String>,
    #[serde(default)]
    pub status: String,
}

/// Which part of the list is open: one rule only (a rule row clicked), one problem opened.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub only: Option<String>,
    pub open: Option<String>,
}

/// The work-folder file that keeps the list of the design `document_id`: one file per open design,
/// named by a hash of its id (SolidCraft's ids are opaque strings).
pub fn model_file(document_id: &str) -> String {
    // FNV-1a, 64 bit.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in document_id.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("machinability-panel-{h:016x}.json")
}

/// The row id of a rule or problem: its kind, the number of its first finding and the faces of
/// its findings, at most [`crate::report::MAX_ROW_FACES`] (the form of a finding's row id).
fn group_id(kind: char, numbers: &[usize], ids: &[String]) -> String {
    let first = numbers.first().map_or(0, |n| n + 1);
    let faces: Vec<&str> = numbers
        .iter()
        .filter_map(|&n| ids.get(n))
        .filter_map(|id| id.split_once('|').map(|(_, f)| f))
        .flat_map(|f| f.split(','))
        .filter(|f| !f.is_empty())
        .take(crate::report::MAX_ROW_FACES)
        .collect();
    format!("{kind}{first}|{}", faces.join(","))
}

/// The list of a rating; `ids` are the findings' row ids (report::rows).
pub fn model(a: &Analysis, ids: &[String], radius: f64) -> Model {
    let mut rules: Vec<Rule> = Vec::new();
    for g in &a.groups {
        let places = g
            .findings
            .iter()
            .filter_map(|&n| {
                let f = a.report.findings.get(n)?;
                let detail = f.location.detail.clone().unwrap_or_default();
                Some(Place {
                    id: ids.get(n).cloned().unwrap_or_default(),
                    text: clip(&format!("{}. {}", n + 1, short_place(&detail))),
                })
            })
            .collect();
        let problem = Problem {
            id: group_id('g', &g.findings, ids),
            severity: severity_word(&severity_id(&g.severity)).to_string(),
            count: g.count,
            measured: g.measured.clone(),
            places,
            findings: g.findings.iter().map(|n| n + 1).collect(),
        };
        match rules.iter_mut().find(|r| r.rule_id == g.rule_id) {
            Some(r) => {
                r.count += g.count;
                r.problems.push(problem);
            }
            None => rules.push(Rule {
                id: String::new(),
                rule_id: g.rule_id.clone(),
                title: g.title.clone(),
                count: g.count,
                points: a
                    .deductions
                    .iter()
                    .find(|d| d.rule_id == g.rule_id)
                    .map_or(0.0, |d| d.points),
                problems: vec![problem],
            }),
        }
    }
    for r in &mut rules {
        let numbers: Vec<usize> = a
            .groups
            .iter()
            .filter(|g| g.rule_id == r.rule_id)
            .flat_map(|g| g.findings.iter().copied())
            .collect();
        r.id = group_id('r', &numbers, ids);
    }
    // Most points first, as the page's deductions (CamCraftLabs#309).
    rules.sort_by(|x, y| y.points.total_cmp(&x.points));
    Model {
        rules,
        radius,
        rating: Vec::new(),
        fixes: Vec::new(),
    }
}

fn places(n: usize) -> String {
    format!("{n} {}", if n == 1 { "place" } else { "places" })
}

/// The text of a rule's row: "<title>: 72 places, -<points> points".
pub fn rule_text(r: &Rule) -> String {
    let points = if r.points > 0.0 {
        format!(", -{} points", panel::mm(r.points))
    } else {
        String::new()
    };
    clip(&format!("{}: {}{points}", r.title, places(r.count)))
}

/// The text of a problem's row: "Cannot be made as designed: 72 places".
pub fn problem_text(p: &Problem) -> String {
    let measured = p
        .measured
        .as_ref()
        .map(|m| format!(" ({m})"))
        .unwrap_or_default();
    clip(&format!("{}: {}{measured}", p.severity, places(p.count)))
}

fn clip(t: &str) -> String {
    rows_of(t, 1).pop().unwrap_or_default()
}

/// The cells of the list as `view` shows it. A rating with no findings has one sentence,
/// [`NONE_FOUND`], in place of an empty table.
pub fn rows(m: &Model, view: &View) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    let mut add = |id: &str, text: &str, indent: i64| {
        let k = out.len() / 3;
        out.push((format!("/findings/{k}/id"), Cell::Text(id.into())));
        out.push((format!("/findings/{k}/text"), Cell::Text(text.into())));
        out.push((format!("/findings/{k}/indent"), Cell::Integer(indent)));
    };
    if m.rules.is_empty() {
        for (i, t) in panel::wrap(NONE_FOUND, WIDTH).iter().enumerate() {
            add(&format!("{INFO_ROW}{i}"), t, 0);
        }
        return out;
    }
    for r in &m.rules {
        if view.only.as_ref().is_some_and(|o| *o != r.rule_id) {
            continue;
        }
        add(&r.id, &rule_text(r), 0);
        for p in &r.problems {
            add(&p.id, &problem_text(p), 1);
            let open = view.only.is_some() || view.open.as_deref() == Some(p.id.as_str());
            if open || p.count == 1 {
                for pl in &p.places {
                    add(&pl.id, &pl.text, 2);
                }
            }
        }
    }
    out
}

/// The id prefix of the rows of a sentence in the list (the clean part's "No problems found"),
/// which name no finding.
pub const INFO_ROW: &str = "none";

/// Whether `row` is a row of a sentence in the list ([`INFO_ROW`] and its line number): a click
/// on it selects nothing and changes nothing (CamCraftLabs#309 review of PR #352).
pub fn is_info_row(row: &str) -> bool {
    row.strip_prefix(INFO_ROW)
        .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

/// A saved panel as the work folder keeps it (`model_file`). An empty file is no panel (the
/// plugin empties the file of a design whose rating it no longer keeps); a file that does not
/// read says so, so that a click tells the user to rate again instead of doing nothing.
pub fn parse_saved(bytes: &[u8]) -> Result<Option<Saved>, String> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    serde_json::from_slice(bytes)
        .map(Some)
        .map_err(|e| format!("The panel's saved list does not read ({e}): press Rate again."))
}

/// The finding numbers of the problem that `row` (a problem row or one of its places) is in,
/// as its row counts them; `None` for a rule row, an unknown row or a list saved before the
/// numbers were kept.
pub fn problem_numbers(m: &Model, row: &str) -> Option<Vec<usize>> {
    match find(m, row)? {
        (_, Some(p)) if !p.findings.is_empty() => Some(p.findings.clone()),
        _ => None,
    }
}

/// What a row id names: a rule (`r`), a problem (`g`) or one finding, and the finding number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rule,
    Problem,
    Finding,
}

/// The kind and the first finding number of a row id.
pub fn kind(row: &str) -> Option<(Kind, usize)> {
    let (head, _) = row.split_once('|')?;
    let (k, n) = match head.chars().next()? {
        'r' => (Kind::Rule, &head[1..]),
        'g' => (Kind::Problem, &head[1..]),
        _ => (Kind::Finding, head),
    };
    n.parse::<usize>().ok().filter(|n| *n > 0).map(|n| (k, n))
}

fn find<'a>(m: &'a Model, row: &str) -> Option<(&'a Rule, Option<&'a Problem>)> {
    for r in &m.rules {
        if r.id == row {
            return Some((r, None));
        }
        for p in &r.problems {
            if p.id == row || p.places.iter().any(|pl| pl.id == row) {
                return Some((r, Some(p)));
            }
        }
    }
    None
}

/// The status after a click on a row (CamCraftLabs#309: faces on the far side are hard to see).
/// SolidCraft 0.60.2 applies only `view.fit` and `view.home` after a plugin run (its
/// `docs/plugins.md`, "View commands"), so the plugin frames the faces and says where the
/// see-through style is: SolidCraft's own **Visual Style** command (`view.visual_style`).
pub fn shown_status(selected: bool) -> &'static str {
    if selected {
        "Selected and framed the row's faces. Hidden behind others? Set SolidCraft's Visual Style to Wireframe."
    } else {
        "SolidCraft found none of this row's faces; its places name them."
    }
}

/// The rule id of the row `row` of the list.
pub fn rule_of<'a>(m: &'a Model, row: &str) -> Option<&'a str> {
    find(m, row).map(|(r, _)| r.rule_id.as_str())
}

/// The view after a click on `row`: a rule shows only its own findings; a problem opens (and a
/// second click closes it); a place keeps the view.
pub fn clicked(m: &Model, view: &View, row: &str) -> View {
    match kind(row) {
        Some((Kind::Rule, _)) => View {
            only: find(m, row).map(|(r, _)| r.rule_id.clone()),
            open: None,
        },
        Some((Kind::Problem, _)) => View {
            only: view.only.clone(),
            open: (view.open.as_deref() != Some(row)).then(|| row.to_string()),
        },
        _ => view.clone(),
    }
}

/// The text under the fix buttons for the chosen row (CamCraftLabs#309: the fix area follows the
/// chosen row): what **Fix chosen** will round, or, for a rule with no automatic fix, the rule's
/// suggested changes from rules.json, with no fix.
pub fn chosen(m: &Model, row: Option<&str>) -> Vec<String> {
    let r = mm(m.radius);
    let sharp: usize = m
        .rules
        .iter()
        .filter(|x| x.rule_id == FIXABLE)
        .map(|x| x.count)
        .sum();
    let found = row.and_then(|row| find(m, row).map(|(rule, problem)| (rule, problem, row)));
    let Some((rule, problem, row)) = found else {
        return vec![if sharp > 0 {
            format!(
                "Click a finding to see its fix. Fix all sharp corners rounds all {sharp} with R{r}."
            )
        } else if m.rules.is_empty() {
            "Nothing to fix.".to_string()
        } else {
            "No automatic fix applies to this rating; click a finding to see the suggested changes."
                .to_string()
        }];
    };
    if rule.rule_id == FIXABLE {
        let what = match (kind(row), problem) {
            (Some((Kind::Finding, _)), _) => "this corner".to_string(),
            // A list saved before the numbers were kept takes the wider `Pick::Like` (fix.rs).
            (Some((Kind::Problem, _)), Some(p)) if p.findings.is_empty() => format!(
                "every corner like this ({} here; this list is older, so maybe more: press Rate again for an exact count)",
                p.count
            ),
            (Some((Kind::Problem, _)), Some(p)) => format!("all {} corners like this", p.count),
            _ => format!("all {} sharp inside corners", rule.count),
        };
        return vec![format!(
            "Fix chosen rounds {what} with R{r}. Undo goes back."
        )];
    }
    // A hole or small radius: the hole and radius buttons act on the row's first finding.
    if let Some((_, n)) = kind(row)
        && let Some(f) = m.fixes.iter().find(|f| f.finding == n)
    {
        let mut out = vec![format!(
            "Finding {n}: press a hole or radius button. Undo goes back."
        )];
        out.extend(f.lines.iter().map(|l| format!("- {l}")));
        return out;
    }
    let mut out = vec![format!(
        "{} has no automatic fix. Suggested changes:",
        rule.title
    )];
    if let Ok(rules) = machinability::rules::rules()
        && let Some(def) = rules.rules.get(&rule.rule_id)
    {
        out.extend(def.suggestions.iter().map(|s| format!("- {}", s.fix)));
    }
    out
}

use panel::mm;
