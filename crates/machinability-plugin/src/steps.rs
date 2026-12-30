//! The tab Fix (CamCraftLabs#1386): one step at a time, a step for each rule that stops the part
//! or makes it costly. This file keeps the steps, moves through them and writes their rows;
//! `steps/make.rs` makes them from a rating, `steps/places.rs` names their places in plain words
//! and `steps/whys.rs` has the short reasons. Notes are no steps: the tab All lists them.
//! Provenance: our own wording and layout.

use crate::list::{Model, Saved};
use crate::report::Cell;
use crate::text::{label, t, tf, tn};
use plugin_panel::steps::{Answer, answer, answer_rows, step_rows};
use serde::{Deserialize, Serialize};

pub mod make;
pub mod open;
pub mod places;
pub mod whys;

/// The panel entries that move through the steps.
pub const BACK: &str = "step-back";
pub const NEXT: &str = "step-next";
pub const WHY: &str = "step-why";
pub const OTHER: &str = "step-other";
/// The panel button **Fix this** calls the entry `fix`, which its dialog and scripts call too: a
/// plugin has at most 32 entries (SolidCraft 0.60.2 `plugin check`).
pub const FIX: &str = "fix";

/// One way to fix a step with a button: the panel entry and the row that it acts on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Way {
    pub entry: String,
    pub row: String,
    /// What the button does, in whole sentences, without the name of the button.
    pub text: Vec<String>,
}

/// One step: all the places of one rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub rule_id: String,
    pub title: String,
    /// It stops the part from being made; else it only costs.
    pub to_fix: bool,
    pub count: usize,
    /// The row id of the rule in the list, which names the faces to select.
    pub row: String,
    pub place: String,
    /// The measured value and the limit of the worst place, as a sentence.
    pub measured: Option<String>,
    /// The reason in a few words, and the whole reason.
    pub short: String,
    pub why: String,
    pub source: String,
    /// Why the button cannot do it here, when that is known.
    pub blocked: Option<String>,
    pub by_hand: Vec<String>,
    pub ways: Vec<Way>,
}

/// The steps of a rating in their order, and which one the tab Fix shows, and how.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Steps {
    pub list: Vec<Step>,
    pub at: usize,
    /// **Why?** is open.
    pub why: bool,
    /// The way that **Fix this** takes.
    pub way: usize,
    /// The step is shown after a fix, so that Undo is worth a line.
    pub fixed: bool,
    /// The places that must be fixed, those to consider, and the notes.
    pub must: usize,
    pub consider: usize,
    pub notes: usize,
    /// Why the part is not ready though nothing may be left to fix, in whole sentences: the
    /// requirement that is not "Passed", and each part of the check that could not run (open.rs).
    #[serde(default)]
    pub open: Vec<String>,
    /// The first of `open` is a requirement that failed.
    #[serde(default)]
    pub failed: bool,
    /// What the last fix says when it left corners or made a new finding.
    #[serde(default)]
    pub told: Option<String>,
    /// The design is no longer the one that was checked. Only for drawing, never kept: an undo
    /// can bring the checked design back.
    #[serde(skip)]
    pub old: bool,
}

impl Steps {
    pub fn now(&self) -> Option<&Step> {
        self.list.get(self.at)
    }

    /// The way that **Fix this** takes now.
    pub fn way(&self) -> Option<&Way> {
        self.now()?.ways.get(self.way)
    }

    /// Moves or opens as the button `entry` says; `Err` is the plain line that says why it cannot.
    pub fn press(&mut self, entry: &str) -> Result<(), &'static str> {
        if self.list.is_empty() {
            return Err(self.nothing());
        }
        match entry {
            BACK if self.at == 0 => return Err(t("step.back.first")),
            BACK => self.go(self.at - 1),
            NEXT if self.at + 1 >= self.list.len() => return Err(t("step.next.last")),
            NEXT => self.go(self.at + 1),
            OTHER => {
                let ways = self.now().map_or(0, |s| s.ways.len());
                if ways < 2 {
                    return Err(t("step.one_way"));
                }
                self.way = (self.way + 1) % ways;
            }
            _ => self.why = !self.why,
        }
        Ok(())
    }

    fn go(&mut self, at: usize) {
        (self.at, self.why, self.way, self.fixed) = (at, false, 0, false);
        self.told = None;
    }

    /// The counts of a part without steps, also the line for a button that has no step to act on.
    pub fn nothing(&self) -> &'static str {
        if self.open.is_empty() {
            t("step.count.none")
        } else {
            t("step.count.open")
        }
    }

    /// The status under the counts when no action has more to say. The blue line names the tab
    /// Fix, so that it is no claim of the tabs without a step (CamCraftLabs#1512).
    pub fn resting(&self) -> String {
        match self.now() {
            Some(s) if has_faces(&s.row) => {
                tf("step.rest.blue", &[("tab", &label("panel.tab.fix"))])
            }
            _ => t("step.rest.shape").to_string(),
        }
    }
}

/// Whether a row id names faces that a click can select.
pub fn has_faces(row: &str) -> bool {
    row.split_once('|').is_some_and(|(_, f)| !f.is_empty())
}

/// After a fix: `new` stays at the step of `old` when some of its places are left, else at the
/// step that took its place. `told` is what the fix says when it left corners or made a new
/// finding: the tab Fix keeps it. Gives the line that counts places, or `None` when the panel had
/// no steps before.
pub fn follow(old: &Model, new: &mut Model, told: Option<&str>) -> Option<String> {
    let old = old.steps.as_ref()?;
    let new = new.steps.as_mut()?;
    let rule = old.now().map(|s| s.rule_id.as_str());
    let same = new
        .list
        .iter()
        .position(|s| Some(s.rule_id.as_str()) == rule);
    new.at = same.unwrap_or_else(|| old.at.min(new.list.len().saturating_sub(1)));
    new.fixed = true;
    new.told = told.map(String::from);
    let must = old.must != new.must || old.consider == new.consider && old.must > 0;
    // The places stand in the steps they belong to, so that the count of the line and the
    // count on top are one story (CamCraftLabs#1512).
    let in_steps = new.list.iter().filter(|s| s.to_fix == must).count();
    let (id, before, after) = if must {
        ("step.fixed.must", old.must, new.must)
    } else {
        ("step.fixed.consider", old.consider, new.consider)
    };
    let line = tf(
        id,
        &[("before", &before), ("after", &after), ("steps", &in_steps)],
    );
    // The number went up: the fix changed the part, and the check counts the changed part, whose
    // places the part before it did not have (CamCraftLabs#1546). That text has the full stop itself.
    Some(if after > before {
        let line = line.trim_end_matches(['.', '。', '।']);
        tf("step.fixed.more", &[("line", &line)])
    } else {
        line
    })
}

/// The two rows on top while the panel has no answer for the design as it is now: what to press.
pub fn unchecked() -> [String; 2] {
    [t("step.answer.none").into(), t("step.press").into()]
}

/// The two rows on top: the answer and the counts. "Ready to make" and "Can be made" stand only
/// when the whole check ran on this design and its requirement, if it has one, passed.
pub fn top(model: &Model) -> [String; 2] {
    let Some(steps) = model.steps.as_ref().filter(|s| !s.old) else {
        return unchecked();
    };
    let must = steps.list.iter().filter(|s| s.to_fix).count();
    let consider = steps.list.len() - must;
    let word = match answer(must, consider) {
        Answer::NotYet => t("step.answer.not_yet"),
        _ if steps.failed => t("step.answer.failed"),
        _ if !steps.open.is_empty() => t("step.answer.open"),
        Answer::Ready => t("step.answer.ready"),
        Answer::Costly => t("step.answer.costly"),
    };
    let counts = if steps.list.is_empty() {
        steps.nothing().to_string()
    } else {
        tf("step.count", &[("fix", &must), ("consider", &consider)])
    };
    [word.into(), counts]
}

/// The cells of the two rows on top.
pub fn top_rows([answer, counts]: &[String; 2]) -> Vec<(String, Cell)> {
    answer_rows(answer, counts)
}

/// The cells of the answer on top and of the tab Fix.
pub fn cells(saved: &Saved) -> Vec<(String, Cell)> {
    let mut out = top_rows(&top(&saved.model));
    // A panel that a version before the steps kept, or a clean one of a design that changed.
    let steps = saved.model.steps.as_ref();
    let Some(steps) = steps.filter(|s| !(s.old && s.list.is_empty())) else {
        out.extend(step_rows("step", &[(false, t("step.old").into())]));
        return out;
    };
    out.extend(step_rows("step", &lines(steps, saved.model.checks.len())));
    out
}

/// What **Fix this** does on the step that shows, or why it is grey, in the list above the step: there
/// **Why?** and the scroll of the step cannot put it out of sight (CamCraftLabs#1498).
pub fn say(model: &Model) -> String {
    let Some(steps) = model.steps.as_ref() else {
        return t("step.press").into();
    };
    let Some(s) = steps.now() else {
        return steps.nothing().into();
    };
    match steps.way() {
        Some(way) => crate::fixarea::named("button.step-fix", way),
        None => crate::ways::brief(s.blocked.as_deref().unwrap_or(t("step.no_button"))).0,
    }
}

/// The sentences of the tab Fix, each with whether it is indented; what the button does stands above
/// them ([`say`]).
pub fn lines(steps: &Steps, checks: usize) -> Vec<(bool, String)> {
    let Some(s) = steps.now() else {
        return clean(steps, checks);
    };
    let head = tf(
        "step.head",
        &[("k", &(steps.at + 1)), ("n", &steps.list.len())],
    );
    let places = tn(("row.places.one", "row.places.other"), s.count, &[]);
    let mut out = vec![(false, head)];
    let mut add = |text: String| out.push((true, text));
    add(tf("step.what", &[("title", &s.title), ("places", &places)]));
    if steps.why {
        add(tf("step.why", &[("why", &s.why)]));
    }
    if steps.way().is_none() {
        // The whole reason, when only its start stands above.
        let whole = s.blocked.iter().filter(|w| crate::ways::brief(w).1);
        whole.for_each(|w| add(w.clone()));
        if let Some(fix) = s.by_hand.first() {
            add(tf("step.by_hand", &[("fix", fix)]));
        }
        add(t("step.then").into());
    }
    after(steps).into_iter().for_each(&mut add);
    add(tf("step.where", &[("place", &s.place)]));
    if has_faces(&s.row) {
        // The advice for faces the block hides stands in the step itself, right under the place,
        // in both views: the fourth window test found it in **Why?** about five scroll steps down.
        // In the status its rows would push the step out of sight (CamCraftLabs#1515).
        add(t("status.selected.hint").into());
    }
    if !steps.why {
        add(tf("step.why", &[("why", &s.short)]));
    }
    s.measured.iter().cloned().for_each(&mut add);
    // Why **Other way** is grey.
    if s.ways.len() == 1 {
        add(t("step.one_way").into());
    }
    if steps.why {
        // The first one stands above already when no button can fix the step.
        let shown = usize::from(s.ways.is_empty());
        if s.by_hand.len() > shown {
            add(t("step.also").into());
            for fix in s.by_hand.iter().skip(shown) {
                add(format!("- {fix}"));
            }
        }
        // The books follow each other with "; " (the rule's own form).
        let books = s.source.split("; ").count();
        let book = s.source.split("; ").next().unwrap_or_default();
        add(tf("step.source", &[("n", &books), ("source", &book)]));
    }
    out.extend(steps.open.iter().map(|x| (false, x.clone())));
    out
}

/// What stands after a fix: what it left or made new, a text that ends with Undo too, else only
/// that Undo takes it back.
fn after(steps: &Steps) -> Option<String> {
    let plain = || steps.fixed.then(|| t("step.undo").to_string());
    steps.told.clone().or_else(plain)
}

/// The tab Fix with nothing to fix and nothing to consider.
fn clean(steps: &Steps, checks: usize) -> Vec<(bool, String)> {
    // What is open stands alone: then nothing says "no problem" or sends the user on.
    let mut out: Vec<(bool, String)> = steps.open.iter().map(|x| (false, x.clone())).collect();
    let ready = out.is_empty();
    if ready {
        out.push((false, tf("step.clean.checks", &[("n", &checks)])));
    }
    if steps.notes > 0 {
        out.push((false, tf("step.clean.notes", &[("n", &steps.notes)])));
    }
    out.extend(after(steps).map(|x| (false, x)));
    if ready {
        out.push((false, t("step.clean.next").into()));
    }
    out.push((false, t("step.clean.own").into()));
    out
}
