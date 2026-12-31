//! The pass/fail requirement of a design (CamCraftLabs#398): a short line such as
//! `score>=70 setups<=2 no "cannot be made"` (its syntax: requirement/syntax.rs), kept in the
//! design itself (SolidCraft design storage, `storage@0.1`), and the verdict of a rating against
//! it: **Passed**, **Failed** or **Needs review**. The panel shows the verdict above the score
//! and `rate` returns it.
//! Provenance: our own code; the idea of a go/no-go line is from qsmits/go-no-go (Apache-2.0,
//! ideas only, no code copied); design storage is SolidCraft's `docs/plugins.md`, "Design
//! storage (`storage@0.1`)", v0.60.2.

mod syntax;

pub use syntax::{Clause, Op, Requirement, What, parse};

use crate::Rated;
use crate::panel::severity_id;
use crate::text::{severity, t, tf, tn};
use findings::letters::{lower, lower_first};
use machinability::Analysis;
use machinability::text::{full_stop, language};
use serde_json::{Value, json};

/// The key of the requirement in the plugin's design document.
pub const KEY: &str = "requirement";
/// The dialog word that removes the design's requirement; an empty field keeps it.
pub const CLEAR: &str = "none";
/// The longest requirement line.
pub const MAX_LEN: usize = 200;
/// What a requirement line looks like, for the error messages and the dialog.
pub const EXAMPLE: &str = "score>=70 setups<=2 no \"cannot be made\"";
/// What the `requirement` field of a call asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// Keep the design's requirement (no field, an empty one, or a panel click).
    Keep,
    /// Remove it ([`CLEAR`]).
    Clear,
    /// Store this line, which reads.
    Set(String),
}

/// The change the call's `requirement` field asks for, checked before anything is rated.
pub fn change(params: &Value) -> Result<Change, String> {
    if crate::options::is_panel_event(params) {
        return Ok(Change::Keep);
    }
    let text = match params.get(KEY) {
        None | Some(Value::Null) => return Ok(Change::Keep),
        Some(Value::String(s)) => s.trim(),
        Some(_) => return Err(t("error.requirement_text").into()),
    };
    if text.is_empty() {
        Ok(Change::Keep)
    } else if text.eq_ignore_ascii_case(CLEAR) {
        Ok(Change::Clear)
    } else {
        parse(text)?;
        Ok(Change::Set(text.to_string()))
    }
}

/// The requirement line in the plugin's design document (`storage.get`'s `document`).
pub fn stored(document: &Value) -> Option<String> {
    document
        .get(KEY)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(String::from)
}

/// The design's requirement after `change`, and the document to store when it differs from
/// `document` (`None`: nothing to write, so no undo step).
pub fn apply_change(document: &Value, change: &Change) -> (Option<String>, Option<Value>) {
    let now = stored(document);
    let want = match change {
        Change::Keep => return (now, None),
        Change::Clear => None,
        Change::Set(t) => Some(t.clone()),
    };
    if want == now {
        return (now, None);
    }
    let mut doc = match document {
        Value::Object(m) => m.clone(),
        _ => serde_json::Map::new(),
    };
    match &want {
        Some(t) => doc.insert(KEY.into(), json!(t)),
        None => doc.remove(KEY),
    };
    (want, Some(Value::Object(doc)))
}

/// The verdict of one term or of the whole requirement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    Passed,
    Failed,
    NeedsReview,
}

impl Verdict {
    pub fn id(self) -> &'static str {
        match self {
            Verdict::Passed => "passed",
            Verdict::Failed => "failed",
            Verdict::NeedsReview => "needs_review",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Verdict::Passed => t("requirement.passed"),
            Verdict::Failed => t("requirement.failed"),
            Verdict::NeedsReview => t("requirement.needs_review"),
        }
    }
}

/// One term against the rating, with the value that decided it.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub clause: String,
    pub verdict: Verdict,
    pub why: String,
}

/// Whether rule `id` ran in this rating (`Analysis::checks` holds the titles of the rules that
/// ran; the stock, travel, thread and finish rules run only with their setting).
fn ran(a: &Analysis, id: &str) -> Result<bool, String> {
    let rules = machinability::rules::rules()?;
    let small = |text: &str| lower(language(), text);
    let title = rules.rules.get(id).map(|r| small(&r.title));
    Ok(title.is_some_and(|t| a.checks.iter().any(|c| small(c) == t)))
}

/// Why rule `id` did not run: the setting it needs.
fn not_run(id: &str) -> String {
    let setting = match id {
        "MACH-STOCK" => "requirement.not_run.stock",
        "MACH-TRAVEL" | "MACH-NEAR-TRAVEL" => "requirement.not_run.travel",
        "MACH-THREAD" | "MACH-THREAD-ENGAGE" => "requirement.not_run.thread",
        "MACH-FINISH" => "requirement.not_run.finish",
        _ => "requirement.not_run.other",
    };
    tf(
        "requirement.not_run",
        &[("rule", &id), ("setting", &t(setting))],
    )
}

/// A term against a part with a face that could not be read (CamCraftLabs#1630). A finding on the other
/// faces fails it; else nobody knows, because no check looked at that face. None: the term is decided as
/// for any other part.
fn unread(c: &Clause, a: &Analysis) -> Option<Check> {
    let own = machinability::unread::RULE;
    let face = a.unread.first()?;
    let found = a.report.findings.iter().filter(|f| f.rule_id != own);
    let failed = match c {
        Clause::Score(..) | Clause::Setups(..) => false,
        Clause::No(What::Any) => found.count() > 0,
        Clause::No(What::Severity(s)) => {
            found.filter(|f| severity_id(&f.severity) == *s).count() > 0
        }
        Clause::No(What::Rule(id)) if id == own => return None,
        Clause::No(What::Rule(id)) => found.filter(|f| f.rule_id == *id).count() > 0,
    };
    (!failed).then(|| Check {
        clause: c.text(),
        verdict: Verdict::NeedsReview,
        why: machinability::unread::what(*face),
    })
}

fn check(c: &Clause, a: &Analysis) -> Result<Check, String> {
    if let Some(open) = unread(c, a) {
        return Ok(open);
    }
    let found = &a.report.findings;
    let (holds, why) = match c {
        Clause::Score(op, limit) => {
            let shown = a.score.round();
            (
                op.holds(shown, *limit),
                tf("requirement.score", &[("score", &format!("{shown:.0}"))]),
            )
        }
        Clause::Setups(op, limit) => {
            let n = a.setups.unwrap_or_default();
            let forms = ("requirement.setups.one", "requirement.setups.other");
            (op.holds(n as f64, *limit), tn(forms, n, &[]))
        }
        Clause::No(What::Any) => (
            found.is_empty(),
            tn(
                ("requirement.all.one", "requirement.all.other"),
                found.len(),
                &[],
            ),
        ),
        Clause::No(What::Severity(s)) => {
            let n = found
                .iter()
                .filter(|f| severity_id(&f.severity) == *s)
                .count();
            let word = lower(language(), severity(s));
            let forms = ("requirement.severity.one", "requirement.severity.other");
            (n == 0, tn(forms, n, &[("severity", &word)]))
        }
        Clause::No(What::Rule(id)) => {
            if !ran(a, id)? {
                let why = not_run(id);
                return Ok(Check {
                    clause: c.text(),
                    verdict: Verdict::NeedsReview,
                    why,
                });
            }
            let n = found.iter().filter(|f| f.rule_id == *id).count();
            let forms = ("requirement.rule.one", "requirement.rule.other");
            (n == 0, tn(forms, n, &[("rule", id)]))
        }
    };
    let verdict = if holds {
        Verdict::Passed
    } else {
        Verdict::Failed
    };
    Ok(Check {
        clause: c.text(),
        verdict,
        why,
    })
}

/// A rating against a requirement.
#[derive(Debug, Clone, PartialEq)]
pub struct Judged {
    pub text: String,
    pub verdict: Verdict,
    pub checks: Vec<Check>,
    /// One sentence: the verdict and the terms that decided it.
    pub summary: String,
}

/// The verdict of the rating `a` against the stored line `text`: **Failed** when a term fails,
/// else **Needs review** when a term cannot be decided from this rating (a rule it names did not
/// run) or the stored line does not read, else **Passed**.
pub fn judge(text: &str, a: &Analysis) -> Judged {
    let checks = parse(text).and_then(|r| {
        r.map(|r| r.clauses)
            .unwrap_or_default()
            .iter()
            .map(|c| check(c, a))
            .collect::<Result<Vec<_>, _>>()
    });
    let checks = match checks {
        Ok(checks) => checks,
        Err(why) => {
            return Judged {
                text: text.into(),
                verdict: Verdict::NeedsReview,
                checks: Vec::new(),
                summary: tf("requirement.unreadable", &[("reason", &why)]),
            };
        }
    };
    let with = |v: Verdict| checks.iter().filter(move |c| c.verdict == v);
    let verdict = if with(Verdict::Failed).next().is_some() {
        Verdict::Failed
    } else if with(Verdict::NeedsReview).next().is_some() {
        Verdict::NeedsReview
    } else {
        Verdict::Passed
    };
    let terms: Vec<String> = match verdict {
        Verdict::Passed => checks.iter().map(|c| c.clause.clone()).collect(),
        v => with(v)
            .map(|c| format!("{} ({})", c.clause, c.why))
            .collect(),
    };
    let summary = format!("{}: {}{}", verdict.label(), terms.join(", "), full_stop());
    Judged {
        text: text.into(),
        verdict,
        checks,
        summary,
    }
}

/// The reply's `requirement`: `null` when the design has none.
pub fn reply(j: Option<&Judged>) -> Value {
    let Some(j) = j else {
        return Value::Null;
    };
    let checks: Vec<Value> = j
        .checks
        .iter()
        .map(|c| json!({"clause": c.clause, "verdict": c.verdict.id(), "why": c.why}))
        .collect();
    json!({"text": j.text, "verdict": j.verdict.id(), "label": j.verdict.label(),
           "summary": j.summary, "checks": checks})
}

/// Puts the verdict of the design's requirement `text` (none: no requirement) in a rating: the
/// reply's `requirement`, the verdict as the first word of the score row, so it shows above the
/// score, and the terms that decided it first under the status rows. The panel's cells follow.
pub fn add(rated: &mut Rated, text: Option<&str>) {
    let judged = text.map(|t| judge(t, &rated.analysis));
    rated.reply[KEY] = reply(judged.as_ref());
    let Some(j) = judged else {
        return;
    };
    let rating = &mut rated.model.rating;
    if let Some(score) = rating.first_mut() {
        *score = format!("{}{} {score}", j.verdict.label(), full_stop());
    }
    let at = rating.len().min(1);
    // "Requirement failed: score>=70 (score 39), ...": the whole line is in Settings and the reply.
    let verdict = lower_first(language(), &j.summary);
    let sentence = tf("requirement.row", &[("verdict", &verdict)]);
    rating.insert(at, sentence.clone());
    if j.verdict != Verdict::Passed {
        open(rated, sentence, j.verdict == Verdict::Failed);
    }
    draw(rated);
}

/// Puts the sentence first of what keeps the part from "Ready to make" (CamCraftLabs#1386).
fn open(rated: &mut Rated, sentence: String, failed: bool) {
    if let Some(steps) = rated.model.steps.as_mut() {
        steps.open.insert(0, sentence);
        steps.failed = failed;
    }
}

/// [`add`] after a fix, with the requirement as it was read from the design. The fix is made, so
/// a failed read does not take it back, but the panel says that the requirement is not checked.
pub fn add_read<E>(rated: &mut Rated, text: Result<Option<String>, E>) {
    match text {
        Ok(text) => add(rated, text.as_deref()),
        Err(_) => {
            open(rated, t("step.open.requirement").into(), false);
            draw(rated);
        }
    }
}

fn draw(rated: &mut Rated) {
    let saved = crate::list::Saved::new(rated.model.clone(), t("status.rated"));
    rated.cells = crate::report::screen(&saved);
}
