//! The rating of a part with faces that the reader could not read (MACH-FACE-UNREAD,
//! CamCraftLabs#1630). What a tool reaches, how thick, deep or wide a place is and what lies next to it
//! can depend on such a face, however far away it is. So only the checks that look at the read faces
//! alone, or at the settings alone, have a result; what the others found is named as not judged.
//! Provenance: our own code.

use crate::analysis::{Analysis, Mark, whole};
use crate::brep::{Brep, Face, UNREAD};
use crate::geom::V;
use crate::rules::{Hit, HitSpec, Rules, hit, rules};
use crate::settings::Settings;
use crate::text::{face_near, full_stop, language, sentences, t, tr};
use crate::{groups, hole_edge, summary};
use findings::letters::lower_first;
use findings::{Finding, Report, Severity};
use std::collections::BTreeSet;

pub const RULE: &str = "MACH-FACE-UNREAD";

/// The checks that look at the faces they name and at nothing else: no ray, no tool, no setup and no
/// count over the part. Their findings stand when no face of theirs touches an unread one.
const OF_ITS_FACES: [&str; 2] = ["MACH-CBORE", "MACH-CLOSED-FOLD"];

/// The checks of the settings. Their findings stand when they name no face.
const OF_THE_SETTINGS: [&str; 5] = [
    "MACH-FINISH",
    "MACH-MATERIAL",
    "MACH-SPINDLE-SPEED",
    "MACH-THREAD",
    "MACH-THREAD-ENGAGE",
];

/// The most unread faces that a sentence names.
const NAMED: usize = 8;

fn is_unread(f: &Face) -> bool {
    f.kind == UNREAD
}

/// The numbers of the faces that could not be read.
pub fn faces(brep: &Brep) -> Vec<usize> {
    let all = brep.faces.iter().filter(|f| is_unread(f));
    all.map(|f| f.id).collect()
}

/// The part with a hole in place of each unread face, and without the edges of these faces.
fn without(brep: &Brep) -> Brep {
    let mut out = brep.clone();
    let unread = faces(brep);
    out.edges
        .retain(|e| !e.faces.iter().any(|x| unread.contains(x)));
    for f in out.faces.iter_mut().filter(|f| is_unread(f)) {
        f.vertices.clear();
        f.triangles.clear();
        f.area = 0.0;
    }
    out
}

/// The unread faces and each face that has an edge with one of them.
fn beside(brep: &Brep) -> BTreeSet<usize> {
    let unread = faces(brep);
    let at = |e: &&crate::brep::Edge| e.faces.iter().any(|x| unread.contains(x));
    let next = brep.edges.iter().filter(at).flat_map(|e| &e.faces);
    next.chain(&unread).copied().collect()
}

/// Whether a finding is true whatever the unread faces look like.
fn stands(rule: &str, own: &[usize], beside: &BTreeSet<usize>) -> bool {
    let apart = !own.iter().any(|f| beside.contains(f));
    OF_THE_SETTINGS.contains(&rule) && own.is_empty()
        || OF_ITS_FACES.contains(&rule) && !own.is_empty() && apart
}

/// The finding that names an unread face; `held` says what could not be judged because of it. It takes
/// no points: a face that nobody looked at is no fault of the part.
fn finding(rules: &Rules, brep: &Brep, f: &Face, held: &str) -> Hit {
    let at = brep.centre(f);
    let spec = HitSpec {
        rule: RULE,
        severity: None,
        what: what(f.id),
        detail: face_near(f.id, &crate::rules::p3(at)),
        measure: None,
        extra: held.to_string(),
        faces: vec![f.id],
        at,
    };
    hit(rules, spec)
}

/// "face 6 could not be read, so it is not checked"
pub fn what(face: usize) -> String {
    tr!("unread.what", face = face)
}

fn numbers<'a>(faces: impl IntoIterator<Item = &'a usize>) -> String {
    let list: Vec<String> = faces.into_iter().map(usize::to_string).collect();
    list.join(", ")
}

/// The unread faces, the first [`NAMED`] of them: each has a finding of its own.
fn unread_numbers(faces: &[usize]) -> String {
    let list = numbers(faces.iter().take(NAMED));
    if faces.len() > NAMED {
        format!("{list}, ...")
    } else {
        list
    }
}

/// Why the answer has no number that needs the whole part, with the faces. No full stop.
fn no_numbers(faces: &[usize]) -> String {
    tr!("unread.numbers", faces = unread_numbers(faces))
}

/// What could not be judged, as one sentence: each check that found something, with its faces.
/// `unmeasured`: a wall beside a hole was met and not measured (CamCraftLabs#1618).
fn not_judged(
    rules: &Rules,
    unread: &[usize],
    held: &[(Finding, Mark)],
    unmeasured: bool,
) -> String {
    let mut list: Vec<(&str, BTreeSet<usize>)> = Vec::new();
    for (f, m) in held {
        let id = f.rule_id.as_str();
        match list.iter_mut().find(|(x, _)| *x == id) {
            Some((_, all)) => all.extend(&m.faces),
            None => list.push((id, m.faces.iter().copied().collect())),
        }
    }
    if unmeasured && list.iter().all(|(id, _)| *id != hole_edge::RULE) {
        list.push((hole_edge::RULE, BTreeSet::new()));
    }
    let titled = list.iter().filter_map(|(id, all)| {
        let title = lower_first(language(), &rules.rules.get(*id)?.title);
        Some(if all.is_empty() {
            title
        } else {
            format!("{title}: {}", numbers(all))
        })
    });
    let titled: Vec<String> = titled.collect();
    if titled.is_empty() {
        return String::new();
    }
    let faces = unread_numbers(unread);
    tr!("unread.held", faces = faces, list = titled.join("; "))
}

/// The rating of a part with at least one unread face.
pub fn analyze(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    let rules = rules()?;
    let mut a = whole(file, &without(brep), s)?;
    a.unread = faces(brep);
    let beside = beside(brep);
    let found = std::mem::take(&mut a.report.findings).into_iter();
    let found = found.zip(std::mem::take(&mut a.marks));
    let (stand, held): (Vec<_>, Vec<_>) =
        found.partition(|(f, m)| stands(&f.rule_id, &m.faces, &beside));
    // The way to such a wall is a ray, and its "about" is a number: an unread face can change both.
    let unmeasured = !std::mem::take(&mut a.not_measured).is_empty();
    let held = not_judged(&rules, &a.unread, &held, unmeasured);

    let stand = stand.into_iter().map(|(f, m)| (f, m.faces, m.at));
    let mut hits: Vec<(Finding, Vec<usize>, V)> = stand.collect();
    let unread = brep.faces.iter().filter(|f| is_unread(f)).enumerate();
    hits.extend(unread.map(|(i, f)| {
        // The sentence names all of these faces, so it is said once.
        let mut h = finding(&rules, brep, f, if i == 0 { &held } else { "" });
        h.finding.location.file = Some(file.to_string());
        (h.finding, h.faces, h.at)
    }));
    hits.sort_by_key(|(f, _, _)| f.severity);
    let fails = hits
        .iter()
        .any(|(f, _, _)| f.severity == Severity::WillFail);
    let list: Vec<Finding> = hits.iter().map(|(f, _, _)| f.clone()).collect();
    let (groups, of) = groups::group(&list);
    a.marks = hits
        .into_iter()
        .zip(of)
        .map(|((f, faces, at), group)| Mark {
            rule_id: f.rule_id,
            faces,
            at,
            group,
        })
        .collect();
    a.problems = groups::summary(&groups);
    a.groups = groups;
    a.report = Report::new(list);

    // Which holes there are, and how many, needs every face.
    a.tapped.clear();
    a.questions.clear();
    let has_result = |title: &String| {
        let ids = OF_ITS_FACES.iter().chain(&OF_THE_SETTINGS);
        ids.chain([&RULE])
            .filter_map(|id| rules.rules.get(*id))
            .any(|r| lower_first(language(), &r.title) == *title)
    };
    a.checks.retain(has_result);

    a.score = f64::NAN;
    a.outlook = None;
    a.verdict = t(if fails {
        "verdict.impossible"
    } else {
        "unread.verdict"
    })
    .into();
    a.setups = None;
    a.setups_text = no_numbers(&a.unread);
    a.summary = sentences(&[
        format!("{}{}", a.setups_text, full_stop()),
        tr!("summary.checked", checks = a.checks.join(", ")),
        summary::not_checked().to_string(),
    ]);
    a.bbox_size = None;
    a.volume = f64::NAN;
    a.envelope = None;
    a.setup_directions.clear();
    a.setup_plan.clear();
    a.setup_plan_text.clear();
    a.hold_ways.clear();
    a.setup_hints.clear();
    a.other_ways.clear();
    a.deductions.clear();
    a.tools.clear();
    Ok(a)
}
