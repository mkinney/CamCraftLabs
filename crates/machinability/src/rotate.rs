//! How to rotate a part that cannot be made from the top (CamCraftLabs#1642): the other sides are
//! tried, each alone and then each with the side opposite to it, and the answer is one line in plain
//! words. It is a hint: the check from the top stays as it is.
//!
//! Each side is tried with the check itself (`analyze`) with that side as its tool direction, so there
//! is one way to count what a tool reaches and how the part is held.
//! Provenance: our own rules of order.

use crate::analysis::{Analysis, Mark, analyze};
use crate::brep::Brep;
use crate::geom::V;
use crate::groups::Group;
use crate::plan::{Hold, faces_text};
use crate::rules::p3;
use crate::settings::{Settings, six_axes, top_only};
use crate::text::{face_near, language, sentences, t, tr, with_language};
use findings::Severity;
use serde::Serialize;

const UNDERCUT: &str = "MACH-UNDERCUT";
/// So many faces are named with their places; more are only numbered.
const NEAR: usize = 3;

/// What the other sides give for a part that cannot be made from the top.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rotation {
    /// The sides that go up, one setup each, in their order; empty when no way up helps.
    pub sides: Vec<String>,
    /// The same as a choice of tool directions (`-x`, `+z,-z`), for a check from there.
    pub directions: String,
    /// The part can be made that way: a tool reaches every place, and nothing else stops it.
    pub made: bool,
    /// The verdict of the check from there; empty when no way up helps.
    pub verdict: String,
    /// The faces that stay out of reach, in whole or in part: from `sides`, or from every side.
    pub faces: Vec<usize>,
    /// The findings of the check from the top that go away when it is rotated (indexes in its report):
    /// whole problems only (`Analysis::groups`).
    pub gone: Vec<usize>,
    /// What to do, in whole sentences: the first line of the result.
    pub text: String,
    /// The line that stands in place of the findings `gone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gone_text: Option<String>,
}

/// [`analyze`], and the hint how to rotate the part when it cannot be made from the top.
pub fn rate(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    let mut a = analyze(file, brep, s)?;
    a.rotate = advise(file, brep, &a, s)?;
    Ok(a)
}

/// Whether the other sides are worth a try: the check `a` was from the top only, and it says that
/// the part cannot be made.
pub fn wanted(a: &Analysis, s: &Settings) -> bool {
    s.directions == top_only() && is_stopped(a)
}

/// The hint for the part that `a` rated with the settings `s`; none for a part that can be made from
/// there, for a check that had other sides already, and when the sides have nothing to say.
pub fn advise(
    file: &str,
    brep: &Brep,
    a: &Analysis,
    s: &Settings,
) -> Result<Option<Rotation>, String> {
    if !wanted(a, s) {
        return Ok(None);
    }
    let from = |directions: &[V]| {
        let mut own = s.clone();
        own.directions = directions.to_vec();
        analyze(file, brep, &own)
    };
    let six = six_axes();
    let one = each(six.chunks(1).skip(1), from)?;
    if let Some(best) = best(&one, is_made) {
        return Ok(Some(rotated(brep, a, best)));
    }
    // One side, then flipped over: a side and the one opposite to it.
    let two = each(six.chunks(2), from)?;
    if let Some(best) = best(&two, is_made) {
        return Ok(Some(rotated(brep, a, best)));
    }
    let out = unreached(a);
    // Then a way that leaves something, which the text names: some places, or another reason.
    let goes_on = |x: &Analysis| !is_stopped(x);
    let reached = |x: &Analysis| !out.is_empty() && unreached(x).is_empty();
    let left = best(&one, goes_on)
        .or_else(|| best(&two, goes_on))
        .or_else(|| best(&one, reached))
        .or_else(|| best(&two, reached));
    if let Some(best) = left {
        return Ok(Some(rotated(brep, a, best)));
    }
    if out.is_empty() {
        return Ok(None);
    }
    none(brep, &from(&six)?).map(Some)
}

/// The checks `from` the ways `ways`, in their order: side by side where there are threads.
fn each<'a>(
    ways: impl Iterator<Item = &'a [V]>,
    from: impl Fn(&[V]) -> Result<Analysis, String> + Sync,
) -> Result<Vec<Analysis>, String> {
    if cfg!(target_arch = "wasm32") {
        return ways.map(from).collect();
    }
    let (language, from) = (language(), &from);
    std::thread::scope(|threads| {
        let run = |way| threads.spawn(move || with_language(language, || from(way)));
        let all: Vec<_> = ways.map(run).collect();
        let done = all.into_iter().map(|t| t.join());
        done.map(|a| a.unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

/// No side and no two opposite sides help; `all` is the check with all six.
fn none(brep: &Brep, all: &Analysis) -> Result<Rotation, String> {
    let faces = unreached(all);
    let rest = if faces.is_empty() {
        tr!("sideup.none.sides", sides = all.setup_directions.join(", "))
    } else {
        tr!("sideup.none.faces", faces = places(brep, &faces))
    };
    Ok(Rotation {
        sides: Vec::new(),
        directions: String::new(),
        made: false,
        verdict: String::new(),
        faces,
        gone: Vec::new(),
        text: sentences(&[t("sideup.none").into(), rest]),
        gone_text: None,
    })
}

fn stops(s: Severity) -> bool {
    matches!(s, Severity::WillFail | Severity::Unsafe)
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

/// The best of the checks that `fits` takes: the part is held in each setup, then the highest score,
/// then the first.
fn best(all: &[Analysis], fits: impl Fn(&Analysis) -> bool) -> Option<&Analysis> {
    let mut fitting = all.iter().filter(|a| !a.setup_plan.is_empty() && fits(a));
    let first = fitting.next()?;
    Some(fitting.fold(first, |b, a| {
        let (free, least) = (not_held(a).len(), not_held(b).len());
        let better = free < least || free == least && a.score > b.score + 1e-9;
        if better { a } else { b }
    }))
}

/// The hint to rotate the part as the check `to` has it; `a` is the check from the top.
fn rotated(brep: &Brep, a: &Analysis, to: &Analysis) -> Rotation {
    let sides = to.setup_directions.clone();
    let faces = unreached(to);
    let ups: Vec<V> = to.setup_plan.iter().map(|p| p.direction).collect();
    let verdict = &to.verdict;
    let head = match (&sides[..], &ups[..]) {
        ([first, second], _) => tr!("sideup.two", first = first, second = second),
        (_, [up, ..]) => t(side_up(*up)).into(),
        _ => String::new(),
    };
    let then = if is_stopped(to) {
        tr!("sideup.stopped", rules = stopping(to).join(", "))
    } else if !faces.is_empty() {
        let faces = places(brep, &faces);
        tr!("sideup.rest", verdict = verdict, faces = faces)
    } else if sides.len() > 1 {
        tr!("sideup.made.two", verdict = verdict)
    } else {
        tr!("sideup.made", verdict = verdict)
    };
    let free = not_held(to);
    let hold = if free.is_empty() {
        String::new()
    } else {
        tr!("sideup.not_held", sides = free.join(", "))
    };
    let gone = gone(a, to);
    Rotation {
        made: is_made(to),
        verdict: verdict.clone(),
        directions: names(&ups),
        gone_text: (!gone.is_empty()).then(|| tr!("sideup.gone", n = gone.len())),
        text: sentences(&[head, then, hold]),
        sides,
        faces,
        gone,
    }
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

/// The words for a check that a button took to another side: where it stands, and the way back.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Words {
    pub now: String,
    pub back: String,
}

pub fn words(a: &Analysis) -> Words {
    let sides = a.setup_directions.join(", ");
    Words {
        now: tr!("sideup.now", sides = sides),
        back: t("sideup.top").into(),
    }
}

/// The words of the row that tries the other sides.
pub fn ask() -> String {
    t("sideup.ask").into()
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
