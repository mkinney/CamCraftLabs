//! Is the panel's check still of the design as it is now? (CamCraftLabs#566). The last check is
//! kept with the design's token and its shape's fingerprint (the machinability plugin's
//! `rated` module: a fresh token alone does not mean an edit), and the `design.changed` listener
//! compares them. The panel holds one check, so one record is kept.
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::kept::Kept;
use crate::steps::{self, Steps};
use crate::text::t;
use machinability_plugin::{listen, rated};
use plugin_panel::lines::{self, Tab, TabLine};
use plugin_panel::{Cell, SAY_ALL, SAY_FIX, SAY_MOLD, WIDTH, say_rows, switch, wrap};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The user storage key of the record.
pub const KEY: &str = "listener";

/// The user storage key of the tab Mold the record keeps: the record names the count of its rows,
/// and the tab itself stands apart, so that a listener run which only empties the rows never reads
/// the tab (CamCraftLabs#1512).
pub const MOLD_KEY: &str = "listener-mold";

/// The lists of what the buttons of a tab do, in the order of [`Last::say`].
pub const SAY: [&str; 3] = [SAY_FIX, SAY_ALL, SAY_MOLD];

/// The mold that **Make mold** made of the checked part (CamCraftLabs#1498).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Made {
    /// The shape of the design with the mold in it.
    pub fingerprint: String,
    /// What the button said.
    pub status: String,
}

/// The check the panel shows, and the status line that goes with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Last {
    pub document_id: String,
    pub revision: Option<String>,
    pub fingerprint: Option<String>,
    pub status: String,
    /// The answer on top and the sentences of the tab Fix (CamCraftLabs#1386): the listener takes
    /// them away when the design is not the checked one, and gives them back when it is again.
    pub top: [String; 2],
    pub step: Vec<(bool, String)>,
    /// The entries of the buttons that are on, with spaces between: they go grey with the steps.
    pub on: String,
    /// What the tabs say of their buttons ([`SAY`]), which is no longer so with the steps gone.
    pub say: [Vec<String>; 3],
    pub made: Option<Made>,
    /// The tab Mold of the checked design, which [`Last::take_away`] keeps out of sight until
    /// the checked shape is back (CamCraftLabs#1512).
    pub mold: Option<Tab>,
    /// How many rows the tab Mold takes in the table. The record keeps this count, and the tab
    /// stands under [`MOLD_KEY`]: a listener run that only empties the rows beyond the stale
    /// heading never reads the tab (CamCraftLabs#1512).
    pub mold_rows: usize,
}

/// The record as user storage keeps it, for [`Last::from_text`]: the same fields as
/// [`Last::to_json`], read in one pass. A field an older version did not keep is `None`, and a
/// version before the grey buttons has no `on`, whose steps then stand without any button.
#[derive(Deserialize)]
struct Record {
    document_id: String,
    #[serde(default)]
    revision: Option<String>,
    #[serde(default)]
    fingerprint: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    top: Option<[String; 2]>,
    #[serde(default)]
    step: Option<Vec<(bool, String)>>,
    #[serde(default)]
    on: Option<String>,
    #[serde(default)]
    say: Option<[Vec<String>; 3]>,
    #[serde(default)]
    made: Option<Made>,
    #[serde(default)]
    /// The count of the rows of the tab Mold, which stands under [`MOLD_KEY`]: the count alone,
    /// for the listener empties the rows without reading the tab (CamCraftLabs#1512).
    mold_rows: Option<usize>,
}

impl From<Record> for Last {
    fn from(r: Record) -> Last {
        // The steps of a version before the grey buttons would stand without any button.
        let (top, step) = if r.on.is_some() {
            (r.top, r.step)
        } else {
            (None, None)
        };
        Last {
            document_id: r.document_id,
            revision: r.revision,
            fingerprint: r.fingerprint,
            status: r.status,
            top: top.unwrap_or_else(steps::unchecked),
            step: step.unwrap_or_else(steps::old),
            on: r.on.unwrap_or_default(),
            say: r.say.unwrap_or_default(),
            made: r.made,
            mold: None,
            mold_rows: r.mold_rows.unwrap_or(0),
        }
    }
}

/// What the design is to the check.
enum Now {
    Checked,
    /// The finished mold of the checked part: Undo leads back to the check.
    Mold,
    Old,
}

/// What the listener writes on the panel.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub status: String,
    pub cells: Vec<(String, Cell)>,
}

impl Last {
    /// The record of a check of the design `token` names; `None` when it names none.
    pub fn new(token: &Value, fingerprint: Option<String>, status: &str) -> Option<Last> {
        Some(Last {
            document_id: rated::design_id(token)?,
            revision: listen::revision(token),
            fingerprint,
            status: status.into(),
            top: steps::unchecked(),
            step: steps::old(),
            on: String::new(),
            say: Default::default(),
            made: None,
            mold: None,
            mold_rows: 0,
        })
    }

    /// The record of `panel`, drawn for the design `token` names with the shape `shape`, over the
    /// record `before` of a panel in the language beside it. A panel that is drawn again (**Show
    /// all**, a line that opens, a step) is still of the part that the mold was made of: a redo is
    /// that mold again (CamCraftLabs#1503). In another language it is not kept: what the button said
    /// is a text of the first one (CamCraftLabs#1504).
    pub fn drawn(
        before: Option<(Last, String)>,
        panel: &Kept,
        token: &Value,
        shape: Option<String>,
    ) -> Option<Last> {
        let same = |(l, spoken): &(Last, String)| {
            *spoken == panel.language && l.is_of_design(token) && l.is_of_shape(shape.as_deref())
        };
        let made = before.filter(same).and_then(|(l, _)| l.made);
        Some(Last {
            made,
            ..panel.record(token, shape)?
        })
    }

    /// The record with what the tabs say of their buttons.
    pub fn with_say(mut self, say: [Vec<String>; 3]) -> Last {
        self.say = say;
        self
    }

    /// The record after **Make mold** said `status`; `shape` is that of the design now.
    pub fn with_made(mut self, shape: Option<String>, status: &str) -> Last {
        self.made = shape.map(|fingerprint| Made {
            fingerprint,
            status: status.into(),
        });
        self
    }

    /// Whether the design that `token` names, with the shape `shape`, is the mold that was made of the
    /// checked part. Not in another session: SolidCraft has no Undo there that leads back to the part.
    pub fn is_mold(&self, token: &Value, shape: Option<&str>) -> bool {
        let made = self.made.as_ref().map(|m| m.fingerprint.as_str());
        made.is_some() && made == shape && self.is_of_design(token)
    }

    /// The record with the answer and the tab Fix of `steps`.
    pub fn with_steps(mut self, steps: &Steps) -> Last {
        (self.top, self.step) = (steps.top(), steps.lines());
        self
    }

    /// The record with the buttons `on`.
    pub fn with_buttons(mut self, on: &[&str]) -> Last {
        self.on = on.join(" ");
        self
    }

    /// The record with the tab Mold `mold` of the checked design, and the count of its rows.
    pub fn with_mold(mut self, mold: &Tab) -> Last {
        self.mold_rows = lines::row_count(mold);
        self.mold = Some(mold.clone());
        self
    }

    /// The flags of the buttons that this check turned on.
    fn buttons(&self, on: bool) -> Vec<(String, Cell)> {
        switch::cells(self.on.split_whitespace(), on)
    }

    /// The record after a click under the new token `now`: the same check with another status.
    pub fn moved(self, now: &Value, status: &str) -> Option<Last> {
        let new = Last::new(now, self.fingerprint, status)?;
        Some(Last {
            document_id: new.document_id,
            revision: new.revision,
            fingerprint: new.fingerprint,
            status: new.status,
            ..self
        })
    }

    /// Whether the check is of the design that `token` names, whatever its shape is now.
    pub fn is_of_design(&self, token: &Value) -> bool {
        rated::design_id(token).is_some_and(|id| id == self.document_id)
    }

    /// The line of a press on the panel when the design `token` names has another shape, `shape`.
    pub fn why_old(&self, token: &Value, shape: Option<&str>) -> &'static str {
        if self.is_mold(token, shape) {
            t("mold.made.about")
        } else if rated::design_id(token).is_some() && !self.is_of_design(token) {
            t("status.other_design")
        } else {
            t("status.stale")
        }
    }

    /// The status after such a press. On the mold what **Make mold** said stays, with
    /// [`Last::why_old`] after it (CamCraftLabs#1503).
    pub fn pressed(&self, token: &Value, shape: Option<&str>) -> String {
        let why = self.why_old(token, shape);
        match &self.made {
            Some(made) if self.is_mold(token, shape) => format!("{} {why}", made.status),
            _ => why.into(),
        }
    }

    /// The cells that take the answer and the steps of this check off the panel, and turn its
    /// buttons off: they work on the checked shape only. The tab Mold keeps its steps out of
    /// sight as well: a click on them would only open their text of another design
    /// (CamCraftLabs#1512).
    pub fn take_away(&self) -> Vec<(String, Cell)> {
        let mut out = self.replaced(&steps::unchecked(), &steps::old(), t("step.press"));
        let stale = lines::rows(crate::mold_tab::BIND, &stale_mold());
        let rows = drawn(&stale);
        out.extend(stale);
        // The listener cannot clear a row: the mold rows of the checked design that the stale
        // heading does not cover become empty (CamCraftLabs#1512). The count stands in the
        // record, so the rows are emptied without reading the tab at all.
        let before = self.mold_rows;
        out.extend(over(crate::mold_tab::BIND, rows, before));
        out
    }

    /// [`Last::take_away`], but on the mold that was made of the part the panel says that it is one.
    pub fn away(&self, token: &Value, shape: Option<&str>) -> Vec<(String, Cell)> {
        if self.is_mold(token, shape) {
            self.replaced(&mold_top(), &mold_step(), t("mold.made.undo"))
        } else {
            self.take_away()
        }
    }

    fn replaced(
        &self,
        top: &[String; 2],
        step: &[(bool, String)],
        say: &str,
    ) -> Vec<(String, Cell)> {
        let mut out = steps::cells_over(top, step, &self.step);
        let rows = |texts: &[String]| texts.iter().map(|x| wrap(x, WIDTH).len()).sum();
        for (bind, before) in SAY.iter().zip(&self.say) {
            out.extend(say_rows(bind, &[say], rows(before)));
        }
        out.extend(self.buttons(false));
        out
    }

    /// The cells that give them back, over those of [`Last::away`]. `given` is the tab Mold the
    /// listener read from [`MOLD_KEY`]; without one, the record's own stands (CamCraftLabs#1512).
    fn give_back(&self, given: Option<&Tab>) -> Vec<(String, Cell)> {
        let gone = [t("step.press"), t("mold.made.undo")].map(|x| wrap(x, WIDTH).len());
        let mut out = steps::cells_over(&self.top, &self.step, &mold_step());
        for (bind, texts) in SAY.iter().zip(&self.say) {
            out.extend(say_rows(bind, texts, gone[0].max(gone[1])));
        }
        let empty = Tab::default();
        let mold = given.or(self.mold.as_ref()).unwrap_or(&empty);
        let kept = lines::rows(crate::mold_tab::BIND, mold);
        let rows = drawn(&kept);
        out.extend(kept);
        // The stale heading took those rows; the ones it had and the kept tab does not fill
        // become empty, for the listener cannot clear a row (CamCraftLabs#1512).
        let taken = lines::row_count(&stale_mold());
        out.extend(over(crate::mold_tab::BIND, rows, taken));
        out.extend(self.buttons(true));
        out
    }

    /// The record as user storage keeps it. The tab Mold stands under [`MOLD_KEY`], kept without
    /// the full text of its closed lines; the record keeps the count of its rows, for the
    /// listener empties them without reading the tab (CamCraftLabs#1512).
    pub fn to_json(&self) -> Value {
        json!({"document_id": self.document_id, "revision": self.revision,
            "fingerprint": self.fingerprint, "status": self.status,
            "top": self.top, "step": self.step, "on": self.on, "say": self.say, "made": self.made,
            "mold_rows": self.mold_rows})
    }

    /// The record as user storage keeps it, parsed in one pass: the fields of [`Last::to_json`]
    /// land straight in a [`Last`], without a [`Value`] between (CamCraftLabs#1512: the listener
    /// runs on a small fixed fuel, and the record now carries the tab Mold). A record whose fields
    /// do not read falls back to [`Last::from_json`], which keeps the defaults of the fields it
    /// cannot read.
    pub fn from_text(text: &str) -> Option<Last> {
        match serde_json::from_str::<Record>(text) {
            Ok(record) => Some(record.into()),
            Err(_) => serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| Last::from_json(&v)),
        }
    }

    /// The record from [`Last::to_json`]'s value; `None` for one that names no design.
    pub fn from_json(v: &Value) -> Option<Last> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(String::from);
        // The steps of a version before the grey buttons would stand without any button.
        let on = text("on");
        let kept = |key| v.get(key).filter(|_| on.is_some());
        Some(Last {
            document_id: text("document_id")?,
            revision: text("revision"),
            fingerprint: text("fingerprint"),
            status: text("status").unwrap_or_default(),
            top: kept("top").and_then(read).unwrap_or_else(steps::unchecked),
            step: kept("step").and_then(read).unwrap_or_else(steps::old),
            on: on.unwrap_or_default(),
            say: v.get("say").and_then(read).unwrap_or_default(),
            made: v.get("made").and_then(read),
            mold: None,
            mold_rows: v
                .get("mold_rows")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(0),
        })
    }

    /// Whether the panel's rows name the faces of a design with the shape `now`: what a click
    /// on a finding needs. The design's id does not say it: SolidCraft gives a design a new one
    /// each time it opens it.
    pub fn is_of_shape(&self, now: Option<&str>) -> bool {
        matches!((self.fingerprint.as_deref(), now), (Some(a), Some(b)) if a == b)
    }

    /// What the design `token` names is to the check as it is now. `fingerprint` is called only when
    /// the token is one of the checked design and not the checked one.
    fn now(&self, token: &Value, fingerprint: impl FnOnce() -> Option<String>) -> Now {
        if !self.is_of_design(token) {
            return Now::Old;
        }
        if self.is_checked_token(token) {
            return Now::Checked;
        }
        let shape = fingerprint();
        match shape.as_deref() {
            shape if self.is_of_shape(shape) => Now::Checked,
            shape if self.is_mold(token, shape) => Now::Mold,
            _ => Now::Old,
        }
    }

    fn is_checked_token(&self, token: &Value) -> bool {
        let now = listen::revision(token);
        now.is_some() && now == self.revision
    }
}

/// The tab Mold while the design is not the checked one: one line that says so
/// (CamCraftLabs#1512).
fn stale_mold() -> Tab {
    Tab {
        lines: vec![TabLine::heading(t("status.stale"))],
        open: None,
    }
}

/// The rows the cells `cells` draw: one for each row of their table.
fn drawn(cells: &[(String, Cell)]) -> usize {
    cells
        .iter()
        .filter(|(path, _)| path.ends_with("/id"))
        .count()
}

/// The tab Mold as [`MOLD_KEY`] keeps it: each closed line's text without its full text, the open
/// line with its text — the listener draws the tab as the check left it, and a click on a "+" line
/// reads the full text from the kept panel of the work folder, never from the tab (CamCraftLabs#1512).
pub fn kept_tab(mold: &Tab) -> Tab {
    Tab {
        lines: mold
            .lines
            .iter()
            .enumerate()
            .map(|(n, l)| TabLine {
                text: l.text.clone(),
                why: l.why.as_ref().map(|why| {
                    if mold.open == Some(n) {
                        why.clone()
                    } else {
                        String::new()
                    }
                }),
            })
            .collect(),
        open: mold.open,
    }
}

/// Empty rows from `from` up to `to`, so that the rows a table had and the new cells do not
/// cover are cleared: `set-data` cannot take a row away (as [`steps::cells_over`]).
fn over(bind: &str, from: usize, to: usize) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    for k in from..to {
        out.extend(plugin_panel::cell_row(bind, k, "", ""));
        out.push((format!("/{bind}/{k}/indent"), Cell::Integer(0)));
    }
    out
}

/// The two rows on top, and the tab Fix, on the finished mold.
fn mold_top() -> [String; 2] {
    [t("mold.made").into(), t("mold.made.undo").into()]
}

fn mold_step() -> Vec<(bool, String)> {
    vec![(false, t("mold.made.about").into())]
}

fn read<T: DeserializeOwned>(v: &Value) -> Option<T> {
    T::deserialize(v).ok()
}

/// The listener's reply and what it writes on the panel (`None`: leave the panel as it is).
/// The same shape under a new token (a click on a finding, an undo) gives the check's own
/// status, answer and steps back, in case an edit in between marked it out of date; else "Ready to
/// make" and the steps go away with the shape that they are about (CamCraftLabs#1386). On the mold that
/// **Make mold** made of the part, what that button said stands again (CamCraftLabs#1498).
pub fn changed(
    last: Option<&Last>,
    token: &Value,
    fingerprint: impl FnOnce() -> Option<String>,
    mold: impl FnOnce() -> Option<Tab>,
) -> (Value, Option<Shown>) {
    let Some(last) = last.filter(|_| rated::design_id(token).is_some()) else {
        return (json!({"checked": false}), None);
    };
    match last.now(token, fingerprint) {
        Now::Old => (
            json!({"checked": true, "stale": true}),
            Some(Shown {
                status: last.why_old(token, None).into(),
                cells: last.take_away(),
            }),
        ),
        Now::Mold => {
            let made = last.made.as_ref();
            (
                json!({"checked": true, "stale": true, "mold": true}),
                made.map(|m| Shown {
                    status: m.status.clone(),
                    cells: last.away(token, Some(&m.fingerprint)),
                }),
            )
        }
        Now::Checked => (
            json!({"checked": true, "stale": false}),
            (!last.is_checked_token(token)).then(|| Shown {
                status: last.status.clone(),
                cells: last.give_back(mold().as_ref()),
            }),
        ),
    }
}
