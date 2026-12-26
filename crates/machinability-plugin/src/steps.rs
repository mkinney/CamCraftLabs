//! The tab Fix (CamCraftLabs#1386): one step at a time, a step for each rule that stops the part
//! or makes it costly. This file keeps the steps, moves through them and writes their rows;
//! `steps/make.rs` makes them from a rating, `steps/places.rs` names their places in plain words
//! and `steps/whys.rs` has the short reasons. Notes are no steps: the tab All lists them.
//! Provenance: our own wording and layout.

use crate::list::{Model, Saved};
use crate::report::Cell;
use crate::text::{t, tf, tn};
use plugin_panel::steps::{Answer, answer, answer_rows, step_rows};
use serde::{Deserialize, Serialize};

pub mod make;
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
    /// What the button does, in whole sentences.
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
    /// The verdict of the design's requirement when it is not "Passed".
    pub note: Vec<String>,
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
            return Err(t("step.count.none"));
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
    }

    /// The status under the counts when no action has more to say.
    pub fn resting(&self) -> &'static str {
        match self.now() {
            Some(s) if has_faces(&s.row) => t("step.rest.blue"),
            _ => t("step.rest.shape"),
        }
    }
}

/// Whether a row id names faces that a click can select.
pub fn has_faces(row: &str) -> bool {
    row.split_once('|').is_some_and(|(_, f)| !f.is_empty())
}

/// After a fix: `new` stays at the step of `old` when some of its places are left, else at the
/// step that took its place. Gives the line that counts places, or `None` when the panel had no
/// steps before.
pub fn follow(old: &Model, new: &mut Model) -> Option<String> {
    let old = old.steps.as_ref()?;
    let new = new.steps.as_mut()?;
    let rule = old.now().map(|s| s.rule_id.as_str());
    let same = new
        .list
        .iter()
        .position(|s| Some(s.rule_id.as_str()) == rule);
    new.at = same.unwrap_or_else(|| old.at.min(new.list.len().saturating_sub(1)));
    new.fixed = true;
    let must = old.must != new.must || old.consider == new.consider && old.must > 0;
    let (id, before, after) = if must {
        ("step.fixed.must", old.must, new.must)
    } else {
        ("step.fixed.consider", old.consider, new.consider)
    };
    Some(tf(id, &[("before", &before), ("after", &after)]))
}

/// The cells of the answer on top and of the tab Fix.
pub fn cells(saved: &Saved) -> Vec<(String, Cell)> {
    let Some(steps) = &saved.model.steps else {
        // A panel that a version before the steps kept.
        let mut out = answer_rows(t("step.answer.none"), "");
        out.extend(step_rows("step", &[(false, t("step.old").into())]));
        return out;
    };
    let must = steps.list.iter().filter(|s| s.to_fix).count();
    let consider = steps.list.len() - must;
    let word = match answer(must, consider) {
        Answer::Ready => t("step.answer.ready"),
        Answer::Costly => t("step.answer.costly"),
        Answer::NotYet => t("step.answer.not_yet"),
    };
    let counts = if steps.list.is_empty() {
        t("step.count.none").to_string()
    } else {
        tf("step.count", &[("fix", &must), ("consider", &consider)])
    };
    let mut out = answer_rows(word, &counts);
    out.extend(crate::panel::rating_rows(&steps.note));
    out.extend(step_rows("step", &lines(steps, saved.model.checks.len())));
    out
}

/// The sentences of the tab Fix, each with whether it is indented.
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
    let why = if steps.why { &s.why } else { &s.short };
    add(tf("step.why", &[("why", why)]));
    add(tf("step.where", &[("place", &s.place)]));
    if let Some(m) = &s.measured {
        add(m.clone());
    }
    match steps.way() {
        Some(way) => way.text.iter().for_each(|x| add(x.clone())),
        None => {
            let why = s.blocked.as_deref().unwrap_or(t("step.no_button"));
            add(why.into());
            if let Some(fix) = s.by_hand.first() {
                add(tf("step.by_hand", &[("fix", fix)]));
            }
            add(t("step.then").into());
        }
    }
    if steps.fixed {
        add(t("step.undo").into());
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
    out
}

/// The tab Fix with nothing to fix and nothing to consider.
fn clean(steps: &Steps, checks: usize) -> Vec<(bool, String)> {
    let mut out = vec![(false, tf("step.clean.checks", &[("n", &checks)]))];
    if steps.notes > 0 {
        out.push((false, tf("step.clean.notes", &[("n", &steps.notes)])));
    }
    if steps.fixed {
        out.push((false, t("step.undo").into()));
    }
    out.push((false, t("step.clean.next").into()));
    out.push((false, t("step.clean.own").into()));
    out
}
