//! Makes the steps of the tab Fix from a check (CamCraftLabs#1386): one for each rule with a place
//! that stops the part or makes it costly, what the button would do there, and their order.
//! Provenance: our own rules of order; the findings are the mold crate's and the fixes fix.rs's.

use super::{Step, Steps, Way, open, places, whys};
use crate::fix::{self, Kind, Plan};
use crate::overview::title;
use crate::report::{MAX_ROW_FACES, Row, parse_row};
use crate::text::{t, tf, tn};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::text::full_stop;
use mold::{Check, Settings};
use plugin_panel::mm;
use plugin_panel::steps::{Rank, order};
use serde_json::Value;

/// The pairs `(first, then)`. Draft tilts a wall about the parting plane, so it makes the wall
/// thinner away from it: the wall (and the tip of a rib) is set before the draft. The radius of a
/// corner follows from the wall, and the draft goes on whole flat walls, before a round takes their
/// edges away: the corners come after both.
/// Sand and plaster casting have the corner rule of the molds (`MOLD-CORNER`), not `CAST-FILLET`.
pub const PAIRS: [(&str, &str); 16] = [
    ("MOLD-WALL", "MOLD-DRAFT"),
    ("MOLD-WALL", "MOLD-DRAFT-TEXTURE"),
    ("MOLD-WALL", "MOLD-CORNER"),
    ("MOLD-RIB-TIP", "MOLD-DRAFT"),
    ("MOLD-DRAFT", "MOLD-CORNER"),
    ("MOLD-DRAFT-TEXTURE", "MOLD-CORNER"),
    ("CAST-WALL", "CAST-DRAFT"),
    ("CAST-WALL", "CAST-DRAFT-SAND"),
    ("CAST-WALL", "CAST-FILLET"),
    ("CAST-DRAFT", "CAST-FILLET"),
    ("CAST-DRAFT-SAND", "CAST-FILLET"),
    ("CAST-WALL", "MOLD-CORNER"),
    ("CAST-DRAFT-SAND", "MOLD-CORNER"),
    ("ROTO-WALL", "MOLD-DRAFT"),
    ("ROTO-WALL", "ROTO-CORNER"),
    ("MOLD-DRAFT", "ROTO-CORNER"),
];

/// Whether the fix of `first` can change the step `then`.
pub fn changes(first: &Step, then: &Step) -> bool {
    PAIRS.contains(&(first.rule_id.as_str(), then.rule_id.as_str()))
}

/// What a check gives the steps.
pub struct Checked<'a> {
    /// The check of the part alone, which the fix buttons plan with.
    pub part: &'a Check,
    /// The check that the panel shows: `part`, for **Make mold** with the mold's findings.
    pub shown: &'a Check,
    pub settings: &'a Settings,
    pub brep: &'a Brep,
    /// The rows of the shown findings (report::rows).
    pub rows: &'a [Row],
    pub bodies: usize,
    /// The shot of the planned mold is below the machine's range (`mold::make::Made::shot_under`).
    pub shot_under: bool,
}

/// How many findings of the check have a severity that `of` takes.
fn count(c: &Check, of: impl Fn(Severity) -> bool) -> usize {
    let findings = c.report.findings.iter();
    findings.filter(|f| of(f.severity)).count()
}

fn must(s: Severity) -> bool {
    matches!(s, Severity::Unsafe | Severity::WillFail)
}

/// `text` as a sentence: with a full stop when it has no end mark.
fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?', '。', '！', '？', '।']) {
        text.to_string()
    } else {
        format!("{text}{}", full_stop())
    }
}

/// `text` without the names of open questions, as " (OPEN-RUBBER-UNDERCUT)": they are for the
/// people who write the rules.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("(OPEN-") {
        let Some((_, after)) = after.split_once(')') else {
            break;
        };
        out.push_str(before.trim_end());
        rest = after;
    }
    out + rest
}

/// The steps of the check `c`.
pub fn steps(c: &Checked) -> Result<Steps, String> {
    let findings = &c.shown.report.findings;
    let mut rules: Vec<&str> = Vec::new();
    for f in findings.iter().filter(|f| f.severity != Severity::Note) {
        if !rules.contains(&f.rule_id.as_str()) {
            rules.push(&f.rule_id);
        }
    }
    let part = places::Part::new(c.brep, c.shown.pull);
    let names = mold::rules::rules()?;
    let plans = [Kind::Draft, Kind::Corners].map(|kind| {
        let needed = rules.iter().any(|r| kind.rules().contains(r));
        (kind, needed.then(|| plan(c, kind)))
    });
    let list: Vec<(Step, f64)> = rules
        .iter()
        .filter_map(|rule| step(c, rule, title(&names, rule), &part, &plans))
        .collect();
    let ranks: Vec<Rank> = list
        .iter()
        .map(|(s, points)| Rank {
            rule: &s.rule_id,
            to_fix: s.to_fix,
            button: s.ways.first().is_some_and(|w| w.entry.is_some()),
            points: *points,
        })
        .collect();
    let process = &c.shown.process;
    Ok(Steps {
        list: order(&ranks, &PAIRS)
            .into_iter()
            .filter_map(|i| list.get(i).map(|(s, _)| s.clone()))
            .collect(),
        // Of the part alone, without the mold's: the check after a fix is of the part, so the counts
        // before and after are of the same things.
        must: count(c.part, must),
        consider: count(c.part, |s| s == Severity::Costly),
        misfit: count(c.shown, must) > count(c.part, must),
        notes: count(c.shown, |s| s == Severity::Note),
        tips: c.shown.hints.len(),
        open: open::open(c.part, c.settings)?,
        material: crate::choices::material_name(&c.shown.material)?,
        mold: c.bodies == 1
            && !mold::rotational::is_rotational(process)
            && !mold::rubber::is_rubber(process)
            && !mold::silicone_check::is_silicone_check(process),
        ..Steps::default()
    })
}

/// The plan of the button for all places of `kind`, as the button itself makes it; `Err` says why
/// it would change nothing.
fn plan(c: &Checked, kind: Kind) -> Result<Plan, String> {
    if c.bodies != 1 {
        return Err(tf("fix.one_body", &[("n", &c.bodies)]));
    }
    fix::plan(c.part, c.brep, kind, None)
}

type Plans = [(Kind, Option<Result<Plan, String>>); 2];

/// The step of `rule` and the number of its places as its points.
fn step(
    c: &Checked,
    rule: &str,
    title: String,
    part: &places::Part,
    plans: &Plans,
) -> Option<(Step, f64)> {
    // The findings of the rule that are more than a note, with their numbers from 0.
    let found: Vec<(usize, &Finding)> = c
        .shown
        .report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.rule_id == rule && f.severity != Severity::Note)
        .collect();
    // The worst place says why.
    let (_, worst) = found
        .iter()
        .find(|(_, f)| must(f.severity))
        .or(found.first())?;
    let measured = match (&worst.why.measured, &worst.why.limit) {
        // "OPEN-..." is the name of a question that no source answers: it is no limit.
        (Some(m), Some(l)) if !l.contains("OPEN-") => {
            Some(tf("step.measured", &[("measured", m), ("limit", l)]))
        }
        (Some(m), _) => Some(tf("step.here", &[("measured", m)])),
        _ => None,
    };
    let mut faces: Vec<usize> = Vec::new();
    let marks = found.iter().filter_map(|(n, _)| c.shown.marks.get(*n));
    for f in marks.filter(|m| m.rule_id == rule).flat_map(|m| &m.faces) {
        if !faces.contains(f) {
            faces.push(*f);
        }
    }
    let numbers: Vec<usize> = found.iter().map(|(n, _)| *n).collect();
    let mut ways = Vec::new();
    let mut blocked = None;
    if let Some((kind, Some(plan))) = plans.iter().find(|(k, _)| k.rules().contains(&rule)) {
        match plan {
            Ok(p) if p.targets.iter().any(|n| numbers.contains(&(n - 1))) => {
                ways.push(button(*kind, p));
            }
            Ok(_) => {}
            Err(why) => blocked = Some(why.clone()),
        }
    }
    ways.extend(worst.suggestions.iter().map(|s| {
        let fix = sentence(&plain(mold::catalog::without_step(&s.fix)));
        let text = vec![tf("step.by_hand", &[("fix", &fix)]), t("step.then").into()];
        Way { entry: None, text }
    }));
    let why = plain(&worst.why.text);
    let step = Step {
        rule_id: rule.to_string(),
        title,
        to_fix: must(worst.severity),
        count: found.len(),
        row: row(c.rows, &numbers),
        place: part.place(rule, &faces),
        measured,
        short: whys::short(rule, &why, c.shot_under),
        why,
        source: worst.why.source.show(),
        blocked,
        ways,
    };
    Some((step, found.len() as f64))
}

/// One row id with the faces of the findings `numbers`, at most [`MAX_ROW_FACES`]. It starts with
/// the number that the first one's own row has: the hints are numbered on from the findings.
pub fn row(rows: &[Row], numbers: &[usize]) -> String {
    let mut picks: Vec<(String, usize)> = Vec::new();
    let ids = numbers
        .iter()
        .filter_map(|n| parse_row(&rows.get(*n)?.id).ok());
    for pick in ids.flatten() {
        if picks.len() < MAX_ROW_FACES && !picks.contains(&pick) {
            picks.push(pick);
        }
    }
    let first = numbers.first().and_then(|n| rows.get(*n));
    let first = first.and_then(|r| r.id.split('|').next()).unwrap_or("0");
    crate::row_id::show(first, &picks)
}

/// The number of items of the list `key` in the parameters of a command.
fn items(params: &Value, key: &str) -> usize {
    params[key].as_array().map_or(0, Vec::len)
}

/// What the button of `kind` does with the plan `p`.
fn button(kind: Kind, p: &Plan) -> Way {
    let count = |forms, n: usize, args: &[(&str, &dyn std::fmt::Display)]| tn(forms, n, args);
    let mut text = Vec::new();
    let entry = match kind {
        Kind::Draft => {
            // The offered step has its angle as "0.5 deg".
            let angles: Vec<f64> = p
                .commands
                .iter()
                .filter_map(|(_, c)| c["angle"].as_str()?.split(' ').next()?.parse().ok())
                .collect();
            // The walls that the commands tilt, and the places of the step that they are in: one
            // place can have more than one wall (CamCraftLabs#1512).
            let walls = p.commands.iter().map(|(_, c)| items(c, "faces")).sum();
            let forms = ("step.places.one", "step.places.other");
            let places = tn(forms, p.targets.len(), &[]);
            let args: [(&str, &dyn std::fmt::Display); 2] =
                [("places", &places), ("deg", &places::range(&angles))];
            text.push(count(("step.draft.one", "step.draft.other"), walls, &args));
            "fix-draft"
        }
        Kind::Corners => {
            let edges: Vec<usize> = p.commands.iter().map(|(_, c)| items(c, "edges")).collect();
            let inside = p.radius.and(edges.first().copied()).unwrap_or_default();
            let outside = edges.iter().sum::<usize>() - inside;
            if let Some(r) = p.radius {
                let forms = ("step.round.one", "step.round.other");
                text.push(count(forms, inside, &[("radius", &mm(r))]));
            }
            let forms = match p.radius {
                Some(_) => ("step.outside_too.one", "step.outside_too.other"),
                None => ("step.outside.one", "step.outside.other"),
            };
            if outside > 0 {
                let radius = places::range(&p.outside);
                text.push(count(forms, outside, &[("radius", &radius)]));
            }
            "fix-corners"
        }
    };
    if !p.skipped.is_empty() {
        let forms = ("step.stay.one", "step.stay.other");
        text.push(count(forms, p.skipped.len(), &[]));
    }
    Way {
        entry: Some(entry.into()),
        text,
    }
}
