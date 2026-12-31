//! Is the panel's check still of the design as it is now? (CamCraftLabs#566). The last check is
//! kept with the design's token and its shape's fingerprint (the machinability plugin's
//! `rated` module: a fresh token alone does not mean an edit), and the `design.changed` listener
//! compares them. The panel holds one check, so one record is kept.
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::kept::Kept;
use crate::steps::{self, Steps};
use crate::text::t;
use machinability_plugin::{listen, rated};
use plugin_panel::{Cell, SAY_ALL, SAY_FIX, SAY_MOLD, WIDTH, label_rows, row_count, switch, wrap};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::iter::repeat_n;

mod other;
pub use other::{FIRST_ROWS, Page, heard, other, unchecked};

/// The user storage key of the record.
pub const KEY: &str = "listener";

/// The lists of what the buttons of a tab do, in the order of [`Last::say`].
pub const SAY: [&str; 3] = [SAY_FIX, SAY_ALL, SAY_MOLD];

/// Whether the design `now` names has a current check: the record is of this design, and of its
/// shape now (CamCraftLabs#1597). One rule for the panel's pages and for every press that acts on
/// the check, not a list of buttons: a design without a current check shows only the "not
/// checked" state, and a press that still arrives in that state changes nothing.
pub fn current(last: Option<&Last>, now: &Value, shape: Option<&str>) -> bool {
    last.is_some_and(|l| l.is_of_design(now) && l.is_of_shape(shape))
}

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
    /// The answer on top and the rows of the tab Fix (CamCraftLabs#1386): the listener takes them away
    /// when the design is not the checked one, and gives them back when it is again. They are broken
    /// into rows once, when the panel is drawn, not at each run of the listener (CamCraftLabs#1512).
    pub top: [String; 2],
    pub step: Vec<(bool, String)>,
    /// The entries of the buttons that are on, with spaces between: they go grey with the steps.
    pub on: String,
    /// The rows of what the tabs say of their buttons ([`SAY`]), which is no longer so with the steps gone.
    pub say: [Vec<String>; 3],
    pub made: Option<Made>,
}

/// [`Last`] as [`Last::to_json`] writes it, with every field of this version.
#[derive(Deserialize)]
struct Record {
    document_id: String,
    revision: Option<String>,
    fingerprint: Option<String>,
    status: String,
    top: [String; 2],
    rows: Vec<(bool, String)>,
    on: String,
    said: [Vec<String>; 3],
    made: Option<Made>,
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
    /// What the tab Mold says in place of its lines (mold_rows.rs); none on the checked design.
    pub mold: Option<&'static str>,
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
            step: steps::broken(&steps::old()),
            on: String::new(),
            say: Default::default(),
            made: None,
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
        self.say = broken(&say);
        self
    }

    /// The record after **Make mold** said `status`; `shape` is that of the design now. The check's
    /// own status becomes the line for the Undo, which leaves no face selected: "Blue on the part"
    /// would be wrong then (CamCraftLabs#1546). A click or a step after the Undo replaces it.
    pub fn with_made(mut self, shape: Option<String>, status: &str) -> Last {
        self.status = t("status.check_back").into();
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
        (self.top, self.step) = (steps.top(), steps::broken(&steps.lines()));
        self
    }

    /// The record with the buttons `on`.
    pub fn with_buttons(mut self, on: &[&str]) -> Last {
        self.on = on.join(" ");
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
    /// buttons off: they work on the checked shape only.
    pub fn take_away(&self) -> Vec<(String, Cell)> {
        let step = steps::broken(&steps::old());
        self.replaced(&steps::unchecked(), &step, t("step.press"))
    }

    /// [`Last::take_away`], but on the mold that was made of the part the panel says that it is one.
    pub fn away(&self, token: &Value, shape: Option<&str>) -> Vec<(String, Cell)> {
        if self.is_mold(token, shape) {
            let step = steps::broken(&mold_step());
            self.replaced(&mold_top(), &step, t("mold.made.undo"))
        } else {
            self.take_away()
        }
    }

    /// The rows `step` over the tab Fix, whether it shows this check or the lines before a check.
    fn replaced(
        &self,
        top: &[String; 2],
        step: &[(bool, String)],
        say: &str,
    ) -> Vec<(String, Cell)> {
        let mut out = steps::cells_over(top, step, self.step.len().max(FIRST_ROWS));
        // Broken into rows once for the three tabs.
        let lines = wrap(say, WIDTH);
        for (bind, before) in SAY.iter().zip(&self.say) {
            let empty = before.len().saturating_sub(lines.len());
            let lines = lines.iter().map(String::as_str);
            out.extend(label_rows(bind, lines.chain(repeat_n("", empty))));
        }
        // One rule (CamCraftLabs#1597): every button that can be grey goes off, as the layout
        // names them, not only the ones this record turned on.
        out.extend(switch::cells(
            switch::switched(&crate::layout::LAYOUT),
            false,
        ));
        out
    }

    /// The cells that give them back, over those of [`Last::away`] and of [`other`].
    fn give_back(&self) -> Vec<(String, Cell)> {
        let gone = [t("step.press"), t("mold.made.undo")].map(|x| row_count(x, WIDTH));
        let mut out = steps::cells_over(&self.top, &self.step, FIRST_ROWS);
        for (bind, rows) in SAY.iter().zip(&self.say) {
            let empty = gone[0].max(gone[1]).saturating_sub(rows.len());
            let rows = rows.iter().map(String::as_str);
            out.extend(label_rows(bind, rows.chain(repeat_n("", empty))));
        }
        out.extend(self.buttons(true));
        out
    }

    /// The record as user storage keeps it.
    pub fn to_json(&self) -> Value {
        json!({"document_id": self.document_id, "revision": self.revision,
            "fingerprint": self.fingerprint, "status": self.status,
            "top": self.top, "rows": self.step, "on": self.on, "said": self.say, "made": self.made})
    }

    /// The record from the text of [`Last::to_json`], as [`Last::from_json`] reads it. That of this
    /// version is read at once, not as a JSON tree first: the listener has little fuel.
    pub fn parse(text: &str) -> Option<Last> {
        match serde_json::from_str::<Record>(text) {
            Ok(r) => Some(Last {
                document_id: r.document_id,
                revision: r.revision,
                fingerprint: r.fingerprint,
                status: r.status,
                top: r.top,
                step: r.rows,
                on: r.on,
                say: r.said,
                made: r.made,
            }),
            Err(_) => Last::from_json(&serde_json::from_str(text).ok()?),
        }
    }

    /// The record from [`Last::to_json`]'s value; `None` for one that names no design.
    pub fn from_json(v: &Value) -> Option<Last> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(String::from);
        // The steps of a version before the grey buttons would stand without any button.
        let on = text("on");
        let kept = |key| v.get(key).filter(|_| on.is_some());
        // A version before the rows kept the sentences.
        let lines = || kept("step").and_then(read).unwrap_or_else(steps::old);
        let said = || v.get("say").and_then(read).map(|say| broken(&say));
        Some(Last {
            document_id: text("document_id")?,
            revision: text("revision"),
            fingerprint: text("fingerprint"),
            status: text("status").unwrap_or_default(),
            top: kept("top").and_then(read).unwrap_or_else(steps::unchecked),
            step: kept("rows")
                .and_then(read)
                .unwrap_or_else(|| steps::broken(&lines())),
            on: on.unwrap_or_default(),
            say: v
                .get("said")
                .and_then(read)
                .or_else(said)
                .unwrap_or_default(),
            made: v.get("made").and_then(read),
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

/// The two rows on top, and the tab Fix, on the finished mold.
fn mold_top() -> [String; 2] {
    [t("mold.made").into(), t("mold.made.undo").into()]
}

fn mold_step() -> Vec<(bool, String)> {
    vec![(false, t("mold.made.about").into())]
}

/// The lines `say` of the tabs broken into rows.
fn broken(say: &[Vec<String>; 3]) -> [Vec<String>; 3] {
    let rows = |texts: &Vec<String>| texts.iter().flat_map(|x| wrap(x, WIDTH)).collect();
    say.each_ref().map(rows)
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
                mold: Some(last.why_old(token, None)),
            }),
        ),
        Now::Mold => {
            let made = last.made.as_ref();
            (
                json!({"checked": true, "stale": true, "mold": true}),
                made.map(|m| Shown {
                    status: m.status.clone(),
                    cells: last.away(token, Some(&m.fingerprint)),
                    mold: Some(t("mold.made.about")),
                }),
            )
        }
        // Also under the token of the check itself: the panel can come back from another design, where it
        // said that it is not of that one (CamCraftLabs#1546).
        Now::Checked => (
            json!({"checked": true, "stale": false}),
            Some(Shown {
                status: last.status.clone(),
                cells: last.give_back(),
                mold: None,
            }),
        ),
    }
}
