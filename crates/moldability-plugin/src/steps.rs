//! The tab Fix (CamCraftLabs#1386): one step at a time, a step for each rule that stops the part
//! or makes it costly. This file keeps the steps, moves through them and writes their rows;
//! `steps/make.rs` makes them from a check, `steps/open.rs` says what could not be checked,
//! `steps/places.rs` names the places in plain words and `steps/whys.rs` has the short reasons.
//! Notes and hints are no steps: the tab All lists them.
//! Provenance: our own wording and layout, after the machinability plugin's tab Fix.

use crate::text::{t, tf, tn};
use plugin_panel::Cell;
use plugin_panel::steps::{Answer, answer, answer_rows, step_rows};
use serde::{Deserialize, Serialize};

pub mod make;
pub mod open;
pub mod places;
pub mod whys;

/// The panel entries of the tab Fix.
pub const FIX: &str = "step-fix";
pub const BACK: &str = "step-back";
pub const NEXT: &str = "step-next";
pub const WHY: &str = "step-why";
pub const OTHER: &str = "step-other";

/// The table that the steps fill.
pub const BIND: &str = "step";

/// One way to fix a step: with a button, or by hand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Way {
    /// The entry that **Fix this** runs; none for a way by hand.
    pub entry: Option<String>,
    /// What the button does, or what to do, in whole sentences.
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
    /// A row id (`report::parse_row`) that names the faces to select.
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
    pub ways: Vec<Way>,
}

/// The steps of a check in their order, and which one the tab Fix shows, and how.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Steps {
    pub list: Vec<Step>,
    pub at: usize,
    /// **Why?** is open.
    pub why: bool,
    /// The way that **Fix this** takes.
    pub way: usize,
    /// The places of the part that must be fixed and those to consider, without the mold's own
    /// (**Make mold** shows them too), the notes and the hints.
    pub must: usize,
    pub consider: usize,
    pub notes: usize,
    pub tips: usize,
    /// The mold of **Make mold** does not fit: a fix of the part alone does not change that.
    #[serde(default)]
    pub misfit: bool,
    /// Why the part is not ready though nothing may be left to fix: each part of the check that
    /// could not run, as a whole sentence (open.rs).
    pub open: Vec<String>,
    /// The material's name, for the sentence that finds no problem.
    pub material: String,
    /// **Make mold** can go on from here: the process has a mold and the design is one body.
    pub mold: bool,
    /// What the last fix did or why it changed nothing, in whole sentences.
    pub told: Option<String>,
}

impl Steps {
    pub fn now(&self) -> Option<&Step> {
        self.list.get(self.at)
    }

    /// The way that **Fix this** takes now.
    pub fn way(&self) -> Option<&Way> {
        self.now()?.ways.get(self.way)
    }

    /// The entry that **Fix this** runs now; `Err` is the plain line that says why it runs none.
    pub fn button(&self) -> Result<&str, &'static str> {
        if self.list.is_empty() {
            return Err(self.nothing());
        }
        let entry = self.way().and_then(|w| w.entry.as_deref());
        entry.ok_or_else(|| t("step.no_button"))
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
        (self.at, self.why, self.way) = (at, false, 0);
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

    /// The status under the counts when no action has more to say.
    pub fn resting(&self) -> &'static str {
        match self.now() {
            Some(s) if has_faces(&s.row) => t("step.rest.blue"),
            _ => t("step.rest.shape"),
        }
    }

    /// The two rows on top: the answer and the counts. "Ready to make" and "Can be made" stand
    /// only when the whole check ran.
    pub fn top(&self) -> [String; 2] {
        let must = self.list.iter().filter(|s| s.to_fix).count();
        let consider = self.list.len() - must;
        let word = match answer(must, consider) {
            Answer::NotYet => t("step.answer.not_yet"),
            _ if !self.open.is_empty() => t("step.answer.open"),
            Answer::Ready => t("step.answer.ready"),
            Answer::Costly => t("step.answer.costly"),
        };
        let counts = if self.list.is_empty() {
            self.nothing().to_string()
        } else {
            tf("step.count", &[("fix", &must), ("consider", &consider)])
        };
        [word.into(), counts]
    }

    /// The sentences of the tab Fix, each with whether it is indented.
    pub fn lines(&self) -> Vec<(bool, String)> {
        let Some(s) = self.now() else {
            return self.clean();
        };
        let head = tf(
            "step.head",
            &[("k", &(self.at + 1)), ("n", &self.list.len())],
        );
        let places = tn(("step.places.one", "step.places.other"), s.count, &[]);
        let mut out = vec![(false, head)];
        let mut add = |text: String| out.push((true, text));
        add(tf("step.what", &[("title", &s.title), ("places", &places)]));
        let why = if self.why { &s.why } else { &s.short };
        add(tf("step.why", &[("why", why)]));
        add(tf("step.where", &[("place", &s.place)]));
        s.measured.iter().for_each(|m| add(m.clone()));
        // A step whose fix can change another one stands before it; the text says so on both.
        let mut earlier = self.list.get(..self.at).unwrap_or_default().iter();
        let mut later = self.list.iter().skip(self.at + 1);
        if let Some(k) = earlier.rposition(|x| make::changes(x, s)) {
            add(tf("step.later", &[("k", &(k + 1))]));
        } else if self.why && later.any(|x| make::changes(s, x)) {
            add(t("step.first").into());
        }
        s.blocked.iter().for_each(|b| add(b.clone()));
        match self.way() {
            Some(way) => way.text.iter().for_each(|x| add(x.clone())),
            None => add(t("step.no_button").into()),
        }
        self.told.iter().for_each(|x| add(x.clone()));
        if self.why {
            // The books follow each other with "; " (the rule's own form).
            let books = s.source.split("; ").count();
            let book = s.source.split("; ").next().unwrap_or_default();
            add(tf("step.source", &[("n", &books), ("source", &book)]));
        }
        out.extend(self.open.iter().map(|x| (false, x.clone())));
        out
    }

    /// The tab Fix with nothing to fix and nothing to consider.
    fn clean(&self) -> Vec<(bool, String)> {
        // What is open stands alone: then nothing says "no problem" or sends the user on.
        let mut out = self.open.clone();
        let ready = out.is_empty();
        if ready {
            out.push(tf("step.clean", &[("material", &self.material)]));
        }
        if self.notes > 0 {
            out.push(tf("step.clean.notes", &[("n", &self.notes)]));
        }
        if self.tips > 0 {
            let forms = ("step.clean.tips.one", "step.clean.tips.other");
            out.push(tn(forms, self.tips, &[]));
        }
        out.extend(self.told.clone());
        if ready && self.mold {
            out.push(t("step.clean.next").into());
        }
        out.push(t("step.clean.own").into());
        out.into_iter().map(|x| (false, x)).collect()
    }

    /// Follows `old` after a fix: stays at the step of `old` when some of its places are left,
    /// else at the step that took its place. Gives the line that counts places.
    pub fn follow(&mut self, old: &Steps) -> String {
        let rule = old.now().map(|s| s.rule_id.as_str());
        let same = self
            .list
            .iter()
            .position(|s| Some(s.rule_id.as_str()) == rule);
        self.at = same.unwrap_or_else(|| old.at.min(self.list.len().saturating_sub(1)));
        // The check after a fix is of the part alone: it does not say that the mold fits now.
        if old.misfit {
            self.misfit = true;
            self.open.push(t("step.open.mold").into());
        }
        let must = old.must != self.must || old.consider == self.consider && old.must > 0;
        let (id, before, after) = if must {
            ("step.fixed.must", old.must, self.must)
        } else {
            ("step.fixed.consider", old.consider, self.consider)
        };
        tf(id, &[("before", &before), ("after", &after)])
    }
}

/// Whether a row id names faces that a click can select.
pub fn has_faces(row: &str) -> bool {
    row.split_once('|').is_some_and(|(_, f)| !f.is_empty())
}

/// The two rows on top while the panel has no answer for the design as it is now.
pub fn unchecked() -> [String; 2] {
    [t("step.answer.none").into(), String::new()]
}

/// The tab Fix while the panel has no answer for the design as it is now.
pub fn old() -> Vec<(bool, String)> {
    vec![(false, t("step.old").into())]
}

/// The cells of the answer on top and of the tab Fix, for rows that were cleared before.
pub fn cells([answer, counts]: &[String; 2], lines: &[(bool, String)]) -> Vec<(String, Cell)> {
    let mut out = answer_rows(answer, counts);
    out.extend(step_rows(BIND, lines));
    out
}

/// [`cells`] over the rows of a tab Fix that shows `before` or [`old`]: `set-data` cannot take a
/// row away, so the rows that are left over become empty.
pub fn cells_over(
    top: &[String; 2],
    lines: &[(bool, String)],
    before: &[(bool, String)],
) -> Vec<(String, Cell)> {
    let rows = |lines: &[(bool, String)]| step_rows(BIND, lines).len() / 3;
    let mut out = cells(top, lines);
    for k in rows(lines)..rows(before) {
        out.extend(plugin_panel::cell_row(BIND, k, "", ""));
        out.push((format!("/{BIND}/{k}/indent"), Cell::Integer(0)));
    }
    out
}

/// The answer and the tab Fix of a panel that never had a check: the settings that **Check part**
/// takes then are the defaults (options.rs), so they are named.
pub fn first() -> ([String; 2], Vec<(bool, String)>) {
    let top = [t("step.answer.none").into(), t("step.start.safe").into()];
    let lines = [
        (false, "step.start"),
        (true, "step.start.material"),
        (true, "step.start.process"),
        (true, "step.start.pull"),
        (false, "step.start.settings"),
    ];
    (top, lines.map(|(i, id)| (i, t(id).to_string())).to_vec())
}
