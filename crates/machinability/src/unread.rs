//! The rating of a part with faces that the reader could not read (MACH-FACE-UNREAD,
//! CamCraftLabs#1630): the other faces are checked, and nothing that needs the whole part is said. The
//! part is checked with a hole in place of each such face, and again with its stand-in moved in and
//! out: a finding that is not the same each time hangs on the face that nobody knows. Where such a face
//! can be the rest of a hole, the part is checked with the whole hole too.
//! Provenance: our own code.

use crate::analysis::{Analysis, Mark, whole};
use crate::brep::{Brep, Face, UNREAD, edge_dir};
use crate::geom::{V, add, cross, len, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, rules};
use crate::settings::Settings;
use crate::text::{face_near, full_stop, language, sentences, t, tr};
use crate::{groups, summary};
use findings::letters::lower_first;
use findings::{Report, Severity};
use std::f64::consts::TAU;

pub const RULE: &str = "MACH-FACE-UNREAD";

/// The rules about the whole part: its size, how it is held, and how it is made.
const OF_THE_PART: [&str; 11] = [
    "MACH-CLAMP",
    "MACH-HOLD",
    "MACH-NEAR-TRAVEL",
    "MACH-SETUPS",
    "MACH-SHEET-BEND",
    "MACH-SHEET-HOLE",
    "MACH-SHEET-PART",
    "MACH-STOCK",
    "MACH-THIN-PART",
    "MACH-TRAVEL",
    "MACH-WASTE",
];

/// How far a stand-in is moved: this share of its size, and at least [`LEAST`] mm.
const SHARE: f64 = 0.1;
const LEAST: f64 = 1.0;
/// The most faces that the sentence about the missing numbers names.
const NAMED: usize = 8;

fn is_unread(f: &Face) -> bool {
    f.kind == UNREAD
}

/// The numbers of the faces that could not be read.
pub fn faces(brep: &Brep) -> Vec<usize> {
    let all = brep.faces.iter().filter(|f| is_unread(f));
    all.map(|f| f.id).collect()
}

/// The part with each unread face changed by `f` and without the edges of these faces.
fn without(brep: &Brep, f: impl Fn(&mut Face)) -> Brep {
    let mut out = brep.clone();
    let unread = faces(brep);
    out.edges
        .retain(|e| !e.faces.iter().any(|x| unread.contains(x)));
    out.faces.iter_mut().filter(|f| is_unread(f)).for_each(f);
    out
}

fn no_mesh(f: &mut Face) {
    f.vertices.clear();
    f.triangles.clear();
    f.area = 0.0;
}

/// Moves a stand-in along its normal, `side` 1 to the outside and -1 to the inside.
fn moved(f: &mut Face, side: f64) {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for k in 0..3 {
        for v in &f.vertices {
            lo[k] = lo[k].min(v[k]);
            hi[k] = hi[k].max(v[k]);
        }
    }
    let size = if f.vertices.is_empty() {
        0.0
    } else {
        len(sub(hi, lo))
    };
    let by: V = scale(f.normal, side * (size * SHARE).max(LEAST));
    f.vertices.iter_mut().for_each(|v| *v = add(*v, by));
}

/// Whether two cylinder faces lie on one cylinder.
fn on_one(a: &Face, b: &Face) -> bool {
    let (Some(x), Some(y), Some(p), Some(q)) = (a.axis, b.axis, a.origin, b.origin) else {
        return false;
    };
    let near = a
        .radius
        .zip(b.radius)
        .is_some_and(|(r, s)| (r - s).abs() < 1e-3);
    near && len(cross(x, y)) < 1e-4 && len(cross(sub(q, p), x)) < 1e-3
}

/// The cylinder that the unread face can be the rest of: two straight edges along its axis lie between
/// the face and faces of that cylinder, as with half of a hole.
fn rest_of<'a>(brep: &'a Brep, unread: &Face) -> Option<&'a Face> {
    let along: Vec<&Face> = brep
        .edges
        .iter()
        .filter(|e| e.line && e.faces.contains(&unread.id))
        .filter_map(|e| {
            let other = e.faces.iter().find(|x| **x != unread.id)?;
            let f = brep.faces.get(*other)?;
            (len(cross(edge_dir(e), f.axis?)) < 1e-4).then_some(f)
        })
        .collect();
    let two = |f: &&&Face| along.iter().filter(|g| on_one(f, g)).count() > 1;
    along.iter().find(two).copied()
}

/// The part with each unread face that can be the rest of a hole as that rest. None without one.
fn with_holes(brep: &Brep) -> Option<Brep> {
    let mut any = false;
    let mut out = without(brep, |_| ());
    for f in out.faces.iter_mut().filter(|f| is_unread(f)) {
        let Some(c) = rest_of(brep, f) else { continue };
        any = true;
        f.kind = c.kind.clone();
        (f.axis, f.origin) = (c.axis, c.origin);
        (f.radius, f.concave) = (c.radius, c.concave);
        // All the way round: how far the read faces go does not matter then.
        let long = c.axis.map_or(0.0, |a| brep.extent(c, a));
        f.area = TAU * c.radius.unwrap_or_default() * long;
    }
    any.then_some(out)
}

/// The finding that names an unread face. It takes no points: a face that nobody looked at is no
/// fault of the part.
fn finding(rules: &Rules, brep: &Brep, f: &Face) -> Hit {
    let at = brep.centre(f);
    let spec = HitSpec {
        rule: RULE,
        severity: None,
        what: what(f.id),
        detail: face_near(f.id, &crate::rules::p3(at)),
        measure: None,
        extra: String::new(),
        faces: vec![f.id],
        at,
    };
    hit(rules, spec)
}

/// "face 6 could not be read, so it is not checked"
pub fn what(face: usize) -> String {
    tr!("unread.what", face = face)
}

/// Why the answer has no number that needs the whole part, with the faces. No full stop.
fn no_numbers(faces: &[usize]) -> String {
    let mut list: Vec<String> = faces.iter().take(NAMED).map(usize::to_string).collect();
    if faces.len() > NAMED {
        list.push("...".into());
    }
    tr!("unread.numbers", faces = list.join(", "))
}

/// The rating of a part with at least one unread face.
pub fn analyze(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    let rules = rules()?;
    let mut a = whole(file, &without(brep, no_mesh), s)?;
    let shifted = [1.0, -1.0].map(|side| without(brep, |f| moved(f, side)));
    let others = shifted.into_iter().chain(with_holes(brep));
    let others: Vec<Analysis> = others
        .map(|b| whole(file, &b, s))
        .collect::<Result<_, _>>()?;

    let same = |f: &findings::Finding| others.iter().all(|o| o.report.findings.contains(f));
    let found = std::mem::take(&mut a.report.findings).into_iter();
    let mut hits: Vec<(findings::Finding, Vec<usize>, V)> = found
        .zip(std::mem::take(&mut a.marks))
        .filter(|(f, _)| !OF_THE_PART.contains(&f.rule_id.as_str()) && same(f))
        .map(|(f, m)| (f, m.faces, m.at))
        .collect();
    hits.extend(brep.faces.iter().filter(|f| is_unread(f)).map(|f| {
        let mut h = finding(&rules, brep, f);
        h.finding.location.file = Some(file.to_string());
        (h.finding, h.faces, h.at)
    }));
    hits.sort_by_key(|(f, _, _)| f.severity);
    let fails = hits
        .iter()
        .any(|(f, _, _)| f.severity == Severity::WillFail);
    let list: Vec<findings::Finding> = hits.iter().map(|(f, _, _)| f.clone()).collect();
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

    a.tapped
        .retain(|x| others.iter().all(|o| o.tapped.contains(x)));
    a.questions
        .retain(|x| others.iter().all(|o| o.questions.contains(x)));
    let left_out = |title: &String| {
        let ids = OF_THE_PART.iter().filter_map(|id| rules.rules.get(*id));
        ids.map(|r| lower_first(language(), &r.title))
            .any(|x| x == *title)
    };
    a.checks.retain(|c| !left_out(c));

    a.unread = faces(brep);
    a.score = f64::NAN;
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
