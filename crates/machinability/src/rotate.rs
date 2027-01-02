//! How to rotate a part that cannot be made from the top (CamCraftLabs#1642): the other sides are
//! tried (search.rs), and the answer is one line in plain words. It is a hint: the check from the top
//! stays as it is.
//!
//! Each side that is named is tried with the check itself (`analyze`) with that side as its tool direction,
//! so there is one way to count what a tool reaches and how the part is held.
//! Provenance: our own rules of order.

use crate::analysis::{Analysis, Mark, analyze};
use crate::brep::Brep;
use crate::geom::V;
use crate::groups::Group;
pub use crate::look::GoOn;
use crate::look::{UNDERCUT, stops};
use crate::outlook::{self, Outlook};
use crate::plan::{Hold, faces_text};
use crate::rules::p3;
use crate::settings::{Settings, top_only};
use crate::text::{face_near, t, tr};
use serde::Serialize;
use std::time::{Duration, Instant};

mod search;
pub use search::advise;

/// So many faces are named with their places; more are only numbered.
const NEAR: usize = 3;
/// The other sides take no longer than this and the check that then runs; the hint says so when it is
/// reached.
pub const LIMIT: Duration = Duration::from_secs(60);

/// What the other sides give for a part that cannot be made from the top.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Rotation {
    /// The sides that go up, one setup each, in their order; empty when no way up helps.
    pub sides: Vec<String>,
    /// The same as a choice of tool directions (`-x`, `+z,-z`), for a check from there.
    pub directions: String,
    /// The part can be made that way: a tool reaches every place, and nothing else stops it.
    pub made: bool,
    /// The verdict of the check from there; empty when no way up helps.
    pub verdict: String,
    /// The faces that stay out of reach, in whole or in part: from `sides`, or from every side that the
    /// part fits the machine with.
    pub faces: Vec<usize>,
    /// The findings of the check from the top that go away when it is rotated (indexes in its report):
    /// whole problems only (`Analysis::groups`).
    pub gone: Vec<usize>,
    /// What to do, in whole sentences: the first line of the result.
    pub text: String,
    /// The line that stands in place of the findings `gone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gone_text: Option<String>,
    /// The sides that make the part, or all of it but `faces`, when no single way up helps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<Needs>,
    /// The sides that cannot go up, because the part is then larger than the machine travel. They are not
    /// tried, and `sides` and `needs` have none of them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub no_fit: Vec<String>,
    /// Whether the part can be made with these sides up, and by which ways (CamCraftLabs#1644); absent when the
    /// sides were not tried to the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outlook: Option<Outlook>,
    /// Every way was tried or ruled out: false when the time was over or the sides could not be tried.
    pub complete: bool,
}

/// The sides that need a setup each. They were checked with exactly these sides, and no smaller set of
/// sides does as well.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Needs {
    pub sides: Vec<String>,
    /// The same as a choice of tool directions, for a check from there.
    pub directions: String,
    /// Nothing stops the part from there; else no set of sides makes it, and the text says why.
    pub made: bool,
    pub verdict: String,
}

/// [`analyze`], and the hint how to rotate the part when it cannot be made from the top. Not for a page
/// or a plugin: it reads the clock of the computer.
pub fn rate(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    rate_and_say(file, brep, s, || {})
}

/// [`rate`]; `trying` is called before the other sides are tried, to say so.
pub fn rate_and_say(
    file: &str,
    brep: &Brep,
    s: &Settings,
    trying: impl FnOnce(),
) -> Result<Analysis, String> {
    let mut a = analyze(file, brep, s)?;
    if wanted(&a, s) {
        trying();
        let start = Instant::now();
        a.rotate = hint(file, brep, &a, s, &|_| start.elapsed() < LIMIT);
        let there = a.rotate.as_ref().and_then(|r| r.outlook.clone());
        outlook::settle(&mut a, there.as_ref())?;
    }
    Ok(a)
}

/// [`advise`], with a tilted setup for a slanted hole (outlook.rs); when it fails, the hint says so in plain
/// words, and the first result stands.
pub fn hint(file: &str, brep: &Brep, a: &Analysis, s: &Settings, go_on: &GoOn) -> Option<Rotation> {
    let mut hint = advise(file, brep, a, s, go_on).unwrap_or_else(|e| Some(failed(&e)))?;
    // A tilted check that fails proves nothing: the part stays "not known".
    if let Ok(Some(way)) = outlook::tilted((file, brep), s, &hint, go_on) {
        hint.outlook = Some(way);
    }
    Some(hint)
}

/// The hint when the other sides could not be tried.
pub fn failed(why: &str) -> Rotation {
    Rotation {
        text: tr!("sideup.failed", reason = why),
        ..Rotation::default()
    }
}

/// Whether the other sides are worth a try: the check `a` was from the top only, and it says that
/// the part cannot be made. Not with a face that could not be read (CamCraftLabs#1630): nobody knows then
/// what a tool reaches, from any side.
pub fn wanted(a: &Analysis, s: &Settings) -> bool {
    s.directions == top_only() && a.unread.is_empty() && is_stopped(a)
}

/// A finding says that the part cannot be made as designed.
fn is_stopped(a: &Analysis) -> bool {
    a.report.findings.iter().any(|f| stops(f.severity))
}

/// The faces that a tool does not reach, in whole or in part.
fn unreached(a: &Analysis) -> Vec<usize> {
    let marks = a.marks.iter().filter(|m| m.rule_id == UNDERCUT);
    let mut out: Vec<usize> = marks.flat_map(|m| m.faces.iter().copied()).collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn is_made(a: &Analysis) -> bool {
    !is_stopped(a) && unreached(a).is_empty()
}

/// The sides on which nothing holds the part.
fn not_held(a: &Analysis) -> Vec<&str> {
    let free = a.setup_plan.iter().filter(|p| p.hold == Hold::None);
    free.map(|p| p.side.as_str()).collect()
}

/// The text that says which side goes up.
fn side_up([x, y, _]: V) -> &'static str {
    if x > 0.5 {
        "sideup.right"
    } else if x < -0.5 {
        "sideup.left"
    } else if y > 0.5 {
        "sideup.back"
    } else if y < -0.5 {
        "sideup.front"
    } else {
        "sideup.bottom"
    }
}

/// `+z,-z`, as `settings::parse_directions` reads the sides `all`.
pub fn names(all: &[V]) -> String {
    let all: Vec<String> = all.iter().map(|d| name(*d)).collect();
    all.join(",")
}

/// `+x`, as `settings::parse_directions` reads a side.
fn name(d: V) -> String {
    let own = ["x", "y", "z"].iter().zip(d).filter(|(_, x)| x.abs() > 0.5);
    let sign = |x: f64| if x > 0.0 { "+" } else { "-" };
    own.map(|(axis, x)| format!("{}{axis}", sign(x))).collect()
}

/// The titles of the rules that stop the part.
fn stopping(a: &Analysis) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for g in a.groups.iter().filter(|g| stops(g.severity)) {
        if !out.contains(&g.title) {
            out.push(g.title.clone());
        }
    }
    out
}

/// The faces, each with its place when they are few.
fn places(brep: &Brep, faces: &[usize]) -> String {
    if faces.len() > NEAR {
        return faces_text(faces);
    }
    let near = |f: &usize| {
        let face = brep.faces.get(*f)?;
        Some(face_near(*f, &p3(brep.centre(face))))
    };
    let all: Vec<String> = faces.iter().filter_map(near).collect();
    all.join("; ")
}

/// The findings of `a` that are not in `to`: a problem of `a` goes when none of its places, the same
/// rule on the same faces, is there.
fn gone(a: &Analysis, to: &Analysis) -> Vec<usize> {
    let there = |m: &Mark| {
        let same = |n: &Mark| n.rule_id == m.rule_id && n.faces == m.faces;
        to.marks.iter().any(same)
    };
    let stays = |i: &usize| a.marks.get(*i).is_none_or(there);
    let groups = a.groups.iter().filter(|g| !g.findings.iter().any(stays));
    let mut out: Vec<usize> = groups.flat_map(|g| g.findings.iter().copied()).collect();
    out.sort_unstable();
    out
}

/// The words of a page: for a check that a button took to another side where it stands and the way back,
/// and for the search what it does now and how it ended.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Words {
    pub now: String,
    pub back: String,
    /// While the other sides are tried, when no way up helps, and when they could not be tried.
    pub trying: String,
    pub none: String,
    pub failed: String,
}

pub fn words(a: &Analysis) -> Words {
    let sides = a.setup_directions.join(", ");
    Words {
        now: tr!("sideup.now", sides = sides),
        back: t("sideup.top").into(),
        trying: trying(),
        none: t("sideup.none").into(),
        failed: failed(t("sideup.broke")).text,
    }
}

/// The line that stands while the other sides are tried.
pub fn trying() -> String {
    t("sideup.trying").into()
}

/// The words of the button that checks the part with the side of the hint up.
pub fn check() -> String {
    t("sideup.check").into()
}

impl Rotation {
    /// How the command line checks the part from there.
    pub fn option(&self) -> Option<String> {
        let directions = &self.directions;
        (!directions.is_empty()).then(|| tr!("sideup.option", directions = directions))
    }
}

impl Analysis {
    /// Whether the finding `i` stands in the list: rotating the part does not take it away.
    pub fn is_listed(&self, i: usize) -> bool {
        let rotate = self.rotate.as_ref();
        rotate.is_none_or(|t| t.gone.binary_search(&i).is_err())
    }

    /// How to rotate the part, and the option that checks it that way: each line as `say` writes it,
    /// with `end` after it. Empty without a hint.
    pub(crate) fn rotate_lines(&self, say: impl Fn(&str) -> String, end: &str) -> String {
        let rotate = self.rotate.iter();
        rotate
            .flat_map(|t| std::iter::once(t.text.clone()).chain(t.option()))
            .map(|line| say(&line) + end)
            .collect()
    }

    /// The findings that go away when the part is rotated, as one line and an empty one.
    pub(crate) fn gone_line(&self, say: impl Fn(&str) -> String) -> String {
        let line = self.rotate.as_ref().and_then(|t| t.gone_text.as_deref());
        line.map(|l| say(l) + "\n\n").unwrap_or_default()
    }

    /// Whether the problem `g` stands in the list.
    pub fn is_group_listed(&self, g: &Group) -> bool {
        g.findings.iter().any(|i| self.is_listed(*i))
    }
}
