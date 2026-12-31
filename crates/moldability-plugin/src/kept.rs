//! The panel of the last check as the work folder keeps it (CamCraftLabs#1386), so that a button of
//! the tab Fix can draw it again without a new check: the answer and the steps, the status, the
//! list of the tab All and the text of the tab Make mold. `set-data` cannot take a row away, so a
//! panel is always cleared and drawn whole.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::layout::LAYOUT;
use crate::make_mold::FIT_RULES;
use crate::mold_tab;
use crate::report::{self, NONE_ROW};
use crate::stale::{Last, SAY};
use crate::steps::{self, Steps};
use crate::text::{language, t};
use machinability::text::with_language;
use plugin_panel::lines::{self, Tab};
use plugin_panel::{self as panel, Cell, switch};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The file in the approved folder: the panel shows one check, so one panel is kept.
pub const FILE: &str = "moldability-panel.json";

/// A panel: what each table shows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// The language that it was made in: it is drawn and compared in that one, whatever the Settings
    /// say by then (CamCraftLabs#1504).
    #[serde(default = "crate::language::english")]
    pub language: String,
    pub steps: Steps,
    pub status: String,
    /// The score and the details.
    pub details: Vec<String>,
    /// The rows of the findings and of the hints: (row id, text).
    pub findings: Vec<(String, String)>,
    pub hints: Vec<(String, String)>,
    /// The advice of the tab Pour (pour.rs).
    #[serde(default)]
    pub pour: crate::pour::Shown,
    /// The lines of the tab All (CamCraftLabs#1415), which of them is chosen, and whether every one
    /// is open. A panel of an older version has no lines.
    #[serde(default)]
    pub overview: Vec<crate::overview::Entry>,
    #[serde(default)]
    pub chosen: Option<usize>,
    #[serde(default)]
    pub all: bool,
    /// The panel was kept by the version that keeps the lines of the tab All (CamCraftLabs#1498):
    /// an empty `overview` of such a panel is a clean check, not a panel of an older version.
    #[serde(default)]
    pub lines: bool,
    /// The tab Make mold (mold_tab.rs).
    pub mold: Tab,
    /// Nothing is missing for a mold, and no press on **Make mold** was refused since the check.
    #[serde(default)]
    pub mold_ready: bool,
    /// The dialog values of the check (options.rs): **Fix this** checks with the stored ones, so
    /// it must know that they are the same.
    #[serde(default)]
    pub values: Value,
}

impl Kept {
    /// The panel whole, for a panel that was cleared, in its own language.
    pub fn cells(&self) -> Vec<(String, Cell)> {
        with_language(&self.language, || self.all_cells())
    }

    /// The record of the check of the design `token` names, whose shape is `shape`, for the listener.
    pub fn record(&self, token: &Value, shape: Option<String>) -> Option<Last> {
        with_language(&self.language, || {
            let last = Last::new(token, shape, &self.status)?;
            let last = last.with_steps(&self.steps).with_buttons(&self.on());
            Some(last.with_say(self.say()))
        })
    }

    fn all_cells(&self) -> Vec<(String, Cell)> {
        let mut out = steps::cells(&self.steps.top(), &self.steps.lines());
        out.extend(report::status_after_fix(&self.status));
        out.extend(crate::overview::cells(self));
        out.extend(panel::list_rows(crate::pour::BIND, &self.pour.rows()));
        out.extend(lines::rows(mold_tab::BIND, &self.mold));
        for (bind, texts) in SAY.iter().zip(self.say()) {
            out.extend(panel::say_rows(bind, &texts, 0));
        }
        let on = self.on();
        out.extend(switch::cells(&on, true));
        out.extend(switch::cells(
            switch::switched(&LAYOUT).filter(|e| !on.contains(e)),
            false,
        ));
        out
    }

    /// What the tabs Fix, All and Mold say of their buttons, above their tables (CamCraftLabs#1498).
    pub fn say(&self) -> [Vec<String>; 3] {
        with_language(&self.language, || {
            [
                self.steps.say(),
                crate::overview::say(self),
                vec![mold_tab::say(&self.mold, self.mold_ready)],
            ]
        })
    }

    /// The buttons that work now; the others are grey, and the tab of each says why.
    pub fn on(&self) -> Vec<&'static str> {
        let works = |entry: &&str| self.works(entry);
        switch::switched(&LAYOUT).filter(works).collect()
    }

    /// Puts what a check does not know in the panel: the dialog `values` of the check, the tab
    /// Make mold with what is missing — the part's own must-fix places beside what the button
    /// needs (CamCraftLabs#1515), so the tab never says nothing is missing while the head says
    /// the part must be fixed — and whether the button can work.
    /// `plan` is the mold that **Make mold** planned, whose numbers the steps of the tab name.
    pub fn complete(
        &mut self,
        values: Value,
        s: &mold::Settings,
        bodies: usize,
        plan: Option<&mold::make::Plan>,
    ) {
        let (machine, gate) = (
            crate::options::machine(&values),
            crate::options::gate(&values),
        );
        let missing = mold_tab::missing(s, machine, gate, bodies, self.must());
        self.mold_ready = missing.is_empty();
        self.mold = mold_tab::tab(&s.process, missing, plan);
        self.values = values;
    }

    /// The tab Make mold when the plan of the mold for the process of `s` says in `why` that the button would
    /// make none (CamCraftLabs#1546): the button is grey.
    pub fn no_mold(&mut self, s: &mold::Settings, why: lines::TabLine) {
        self.mold_ready = false;
        self.mold = mold_tab::tab(&s.process, vec![why], None);
    }

    /// How many steps of the part itself must be fixed. A mold that does not fit its machine is a step
    /// too, but not one of the part.
    pub fn must(&self) -> usize {
        let of_part = |x: &&steps::Step| x.to_fix && !FIT_RULES.contains(&x.rule_id.as_str());
        self.steps.list.iter().filter(of_part).count()
    }

    fn works(&self, entry: &str) -> bool {
        let s = &self.steps;
        let ways = || s.list.iter().flat_map(|x| &x.ways);
        match entry {
            steps::FIX => s.button().is_ok(),
            steps::BACK => s.at > 0,
            steps::NEXT => s.at + 1 < s.list.len(),
            steps::WHY => !s.list.is_empty(),
            steps::OTHER => s.now().is_some_and(|x| x.ways.len() > 1),
            "show-all" => !self.overview.is_empty(),
            "make-mold" => self.mold_ready,
            fix => ways().any(|w| w.entry.as_deref() == Some(fix)),
        }
    }
}

/// A kept panel from its file; none for an empty or unreadable one (an older version's).
pub fn parse(bytes: &[u8]) -> Option<Kept> {
    serde_json::from_slice(bytes).ok()
}

/// The tab Pour without a check: which processes it is for.
fn no_advice() -> Vec<(String, Cell)> {
    panel::list_rows(crate::pour::BIND, &crate::pour::Shown::default().rows())
}

/// The lines about the buttons while the panel has no check: that is why they are grey.
fn say_first() -> Vec<(String, Cell)> {
    // Broken into rows once for the three lists: the listener draws them too.
    let lines = panel::wrap(t("step.press"), panel::WIDTH);
    let say = |bind| panel::label_rows(bind, lines.iter().map(String::as_str));
    SAY.into_iter().flat_map(say).collect()
}

/// The panel after a check that did not finish: no rows of an old check; the top and the status
/// say so, and each tab says what went wrong and what to do.
pub fn failed_cells(problem: &str, todo: &str) -> Vec<(String, Cell)> {
    // Broken into rows once for all the tables and lists: the listener draws this page too.
    let mut said = panel::wrap(problem, panel::WIDTH);
    let mut todo = panel::wrap(todo, panel::WIDTH);
    said.extend_from_slice(&todo);
    // What to do stands in the tabs: pressing Check part again may not be it.
    let mut out = panel::steps::answer_rows(t("step.answer.none"), "");
    out.extend(panel::line_rows(steps::BIND, steps::BIND, &said));
    out.extend(report::status(&[t("status.not_checked")]));
    // The tab Pour gives the reason and the doing as the other tabs do (CamCraftLabs#1512).
    for bind in [panel::overview::BIND, mold_tab::BIND, crate::pour::BIND] {
        out.extend(panel::line_rows(bind, NONE_ROW, &said));
    }
    // The say lists say what to do: a check that failed does not stand corrected by pressing
    // Check part again (CamCraftLabs#1498). A list has at least one row.
    todo.resize(todo.len().max(1), String::new());
    for bind in SAY {
        out.extend(panel::label_rows(bind, todo.iter().map(String::as_str)));
    }
    // No [`no_advice`] under the reason: the process list would write over the reason's rows,
    // for both number from the first row of the table (CamCraftLabs#1512).
    out
}

/// Why the last check did not finish, and on which design: the listener draws the same rows again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Failed {
    /// The language that the reason was said in: its rows are drawn in that one (CamCraftLabs#1538).
    #[serde(default = "crate::language::english")]
    pub language: String,
    pub design: Option<String>,
    pub problem: String,
    pub todo: String,
    /// The rows of the problem, of what to do, of the status and of the tab Pour, counted as the check
    /// fails: the listener empties them on its small fixed fuel (CamCraftLabs#1515). A version before that
    /// kept none.
    #[serde(default)]
    pub rows: Option<[usize; 4]>,
    /// The fingerprint of the design that the reason is about; none when it could not be measured, and of
    /// an older version.
    #[serde(default)]
    pub shape: Option<String>,
    /// The rows of the page without the reason, in the order of [`LISTS`]: when an Undo brings back the
    /// design that failed, the reason is drawn over that page. Counted as the check fails, as `rows` is.
    #[serde(default)]
    pub first: Option<[usize; 8]>,
}

/// The tables and lists that a failed check fills, each with the column of its texts; not the two rows on
/// top, which every panel has.
const LISTS: [(&str, &str); 8] = [
    (steps::BIND, "text"),
    (panel::overview::BIND, "text"),
    (mold_tab::BIND, "text"),
    (SAY[0], "label"),
    (SAY[1], "label"),
    (SAY[2], "label"),
    (panel::STATUS, "label"),
    (crate::pour::BIND, "text"),
];

impl Failed {
    /// The record of a check of the design `token` names, whose shape is `shape`; `first` are the cells
    /// of its page without the reason ([`first_cells`]).
    pub fn new(
        token: &Value,
        (problem, todo): (&str, &str),
        shape: Option<String>,
        first: &[(String, Cell)],
    ) -> Failed {
        Failed {
            language: language().into(),
            design: machinability_plugin::rated::design_id(token),
            problem: problem.into(),
            todo: todo.into(),
            rows: Some(counted(problem, todo)),
            shape,
            first: Some(LISTS.map(|(bind, column)| panel::rows_of(first, bind, column))),
        }
    }

    /// The reason for the design `now` names as it is now: it stands only while the design has the shape
    /// that failed, for one that gets a body is no longer without a part (CamCraftLabs#1546). Else it is a
    /// reason of no design, whose rows [`unchecked_cells`] empties. `shape` gives the shape now and is
    /// called only for the design that failed; one that cannot be measured says nothing against it.
    pub fn as_of(mut self, now: &Value, shape: impl FnOnce() -> Option<String>) -> Failed {
        let own =
            self.design.is_some() && self.design == machinability_plugin::rated::design_id(now);
        if own
            && let Some(then) = &self.shape
            && shape().is_some_and(|s| s != *then)
        {
            self.design = None;
        }
        self
    }

    /// The page that says why.
    pub fn cells(&self) -> Vec<(String, Cell)> {
        with_language(&self.language, || failed_cells(&self.problem, &self.todo))
    }

    /// How many rows [`failed_cells`] fills in each of [`LISTS`]. The tab Pour shows the reason's rows,
    /// not the process list (CamCraftLabs#1512).
    fn left(&self) -> [usize; 8] {
        let count = || with_language(&self.language, || counted(&self.problem, &self.todo));
        let [problem, todo, status, pour] = self.rows.unwrap_or_else(count);
        let both = problem + todo;
        [both, both, both, todo, todo, todo, status, pour]
    }
}

/// The rows that [`failed_cells`] needs for the problem, the doing, the status and the tab Pour, in
/// the language of the run. The tab Pour shows the reason's rows, not the process list, so its
/// count is the reason's and the doing's together (CamCraftLabs#1512).
fn counted(problem: &str, todo: &str) -> [usize; 4] {
    let rows = |text: &str| panel::row_count(text, panel::WIDTH);
    let (problem, todo) = (rows(problem), rows(todo));
    [problem, todo, rows(t("status.not_checked")), problem + todo]
}

/// The panel of the design `now` names, which no check has filled: why its check failed, or what to do
/// first. With `noted`, the status that an entry drew last, the cells also empty every row that such a
/// panel can still show, for the listener, which cannot clear it (CamCraftLabs#1498).
pub fn unchecked_cells(
    failed: Option<&Failed>,
    now: &Value,
    mold: &Tab,
    noted: Option<&str>,
    values: Option<&Value>,
) -> Vec<(String, Cell)> {
    let id = machinability_plugin::rated::design_id(now);
    let own = failed.filter(|f| id.is_some() && f.design == id);
    let mut cells = own.map_or_else(|| first_cells(mold, values), Failed::cells);
    // One rule (CamCraftLabs#1597): a design without a current check shows only the "not
    // checked" state, so every button that can be grey goes off here, as the layout names them.
    cells.extend(switch::cells(switch::switched(&LAYOUT), false));
    let Some(noted) = noted else { return cells };
    let noted = panel::row_count(noted, panel::WIDTH);
    // The reason can come back over the page without it; those of another design's reason must go.
    let left = match own {
        Some(own) => own.first,
        None => failed.map(Failed::left),
    };
    let Some(left) = left else {
        panel::empty_after(&mut cells, &[(panel::STATUS, "label", noted)]);
        return cells;
    };
    let left = LISTS.iter().zip(left).map(|(&(bind, column), rows)| {
        let least = if bind == panel::STATUS { noted } else { 0 };
        (bind, column, rows.max(least))
    });
    panel::empty_after(&mut cells, &left.collect::<Vec<_>>());
    cells
}

/// The tab All before the first check.
fn first_all() -> Vec<(String, Cell)> {
    let list = panel::Item::new(NONE_ROW, t("panel.first"), 0);
    panel::item_rows(plugin_panel::overview::BIND, &[list])
}

/// The tabs All and Pour of [`first_cells`], for the second listener (lists.rs).
pub fn first_lists() -> Vec<(String, Cell)> {
    let mut out = first_all();
    out.extend(no_advice());
    out
}

/// The panel before the first check: what to press, and what is checked then, with the settings
/// the user chose (CamCraftLabs#1515). `mold` is the tab Mold. No button but the two at the top
/// is on.
pub fn first_cells(mold: &Tab, values: Option<&Value>) -> Vec<(String, Cell)> {
    let (top, lines) = steps::first(values);
    let mut out = steps::cells(&top, &lines);
    out.extend(report::status(&[t("status.not_checked_yet")]));
    out.extend(first_all());
    out.extend(lines::rows(mold_tab::BIND, mold));
    out.extend(say_first());
    out.extend(no_advice());
    out
}
