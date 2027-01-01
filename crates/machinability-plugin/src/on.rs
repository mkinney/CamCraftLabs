//! Which of the panel's buttons work now; the others are grey (`plugin_panel::switch`) and the text
//! beside them says why. A rating finds out once what each fix can do ([`of`], ways.rs), and every
//! drawing asks for the chosen row and the step that shows ([`entries`]). The listener turns the
//! fixes off when the design changes ([`changed`]).
//! Provenance: our own rules; what a fix can do is the machinability crate's.

use crate::list::{FIXABLE, Kind, Model, Saved, find, kind};
use crate::make_it::ASK_ENTRY;
use crate::other_sides;
use crate::report::{Cell, LAYOUT};
use crate::steps::make::Rating;
use crate::steps::{BACK, FIX, NEXT, OTHER, WHY, Way};
use crate::ways::{self, ROUND, RowWays};
use plugin_panel::switch::{cells, switched};
use serde::{Deserialize, Serialize};

/// The user storage key of the entries that are on in the panel, for the listener: the rows of the
/// status, then a list with spaces, which costs little of its fixed fuel.
pub const KEY: &str = "on";

/// What the fixes can do on a rated part.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct On {
    /// The round and the hole fixes take a design with one body.
    pub bodies: usize,
    /// What each row has.
    #[serde(default)]
    pub rows: Vec<RowWays>,
    /// Why the part gets no Make it page.
    pub no_page: Option<String>,
}

impl On {
    fn row(&self, row: &str) -> Option<&RowWays> {
        self.rows.iter().find(|r| r.row == row)
    }

    /// The ways to fix `row`, the one that **Fix chosen** takes first.
    pub fn ways(&self, row: &str) -> &[Way] {
        self.row(row).map_or(&[], |r| &r.ways)
    }

    /// Why no corner of `row` is rounded, or why it has no button.
    pub fn why(&self, row: &str) -> Option<&str> {
        self.row(row)?.why.as_deref()
    }

    /// The way that rounds the corners of `row`.
    pub fn round(&self, row: &str) -> Option<&Way> {
        self.ways(row).iter().find(|w| w.entry == ROUND)
    }
}

/// What the fixes can do on the rating `r` of a design with `bodies` bodies, whose list is `m`.
pub fn of(r: &Rating, m: &Model, bodies: usize) -> On {
    let whole = crate::whole(r.brep);
    let rows = match &whole {
        Ok(()) => ways::all(r, m, bodies),
        // No button changes a part with an unread face (CamCraftLabs#1630).
        Err(why) => ways::none(m, why),
    };
    On {
        bodies,
        rows,
        no_page: whole
            .and_then(|()| crate::make_it::few(r.brep.faces.len()))
            .err(),
    }
}

/// The entries of the buttons that work in the panel `saved`, while the design is as it was rated.
pub fn entries(saved: &Saved) -> Vec<&'static str> {
    switched(&LAYOUT).filter(|e| works(saved, e)).collect()
}

fn works(saved: &Saved, entry: &str) -> bool {
    let m = &saved.model;
    let steps = m.steps.as_ref().filter(|s| !s.list.is_empty());
    match entry {
        FIX => steps.is_some_and(|s| s.way().is_some()),
        BACK => steps.is_some_and(|s| s.at > 0),
        NEXT => steps.is_some_and(|s| s.at + 1 < s.list.len()),
        WHY => steps.is_some(),
        OTHER => steps
            .and_then(|s| s.now())
            .is_some_and(|s| s.ways.len() > 1),
        "show-all" => !m.rules.is_empty(),
        other_sides::ENTRY => m.sides.ask,
        _ => match &m.on {
            Some(on) => fix_works(saved, on, entry),
            // A list of a version before the grey buttons: Check part finds out what works.
            None => entry == ASK_ENTRY,
        },
    }
}

fn fix_works(saved: &Saved, on: &On, entry: &str) -> bool {
    let m = &saved.model;
    match entry {
        ASK_ENTRY => on.no_page.is_none(),
        "fix-all" => {
            let rule = m.rules.iter().find(|r| r.rule_id == FIXABLE);
            rule.is_some_and(|r| on.round(&r.id).is_some())
        }
        // One place stands for its whole problem.
        "fix-like" => saved.chosen.as_deref().is_some_and(|row| {
            let problem = find(m, row).and_then(|(_, p)| p);
            let one = matches!(kind(row), Some((Kind::Finding, _)));
            let row = problem.filter(|_| one).map_or(row, |p| &p.id);
            on.round(row).is_some()
        }),
        _ => ways::chosen(saved).is_some(),
    }
}

/// Whether the button `entry` needs the design as it was rated: it changes the shape, or tries the other
/// sides of it.
fn is_fix(entry: &str) -> bool {
    entry.starts_with(FIX) || entry == other_sides::ENTRY
}

/// Whether a press of the button `entry` needs a rating (CamCraftLabs#1597): each one that can be grey, but
/// for **Make it**, which checks the design first, and the fixes that **Fix this** and **Fix chosen** run.
pub fn needs_check(entry: &str) -> bool {
    entry != ASK_ENTRY && (is_fix(entry) || switched(&LAYOUT).any(|e| e == entry))
}

/// The flags of every button that can be grey, for the panel `saved`.
pub fn rows(saved: &Saved) -> Vec<(String, Cell)> {
    let old = saved.model.steps.as_ref().is_some_and(|s| s.old);
    let on = entries(saved);
    let shows = |e: &&str| on.contains(e) && !(old && is_fix(e));
    let (yes, no): (Vec<&str>, Vec<&str>) = switched(&LAYOUT).partition(shows);
    let mut out = cells(yes, true);
    out.extend(cells(no, false));
    out
}

/// What the design is to the panel, for the listener (listen.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Design {
    /// As it was rated.
    Rated,
    /// Another shape, or other data in it.
    Changed,
    /// Another design, or one without a rating.
    Other,
}

/// [`KEY`]'s text for the panel `saved`.
pub fn record(saved: &Saved) -> String {
    let rows = crate::panel::status_len(&saved.status);
    format!("{rows} {}", entries(saved).join(" "))
}

/// The rows of the status that the panel shows, from [`KEY`]'s text: a status over it fills them all.
pub fn status_rows(record: Option<&str>) -> usize {
    let first = record.and_then(|r| r.split(' ').next());
    let rows = first.and_then(|n| n.parse().ok()).unwrap_or(0);
    rows.max(crate::panel::STATUS_ROWS)
}

/// The flags that the listener writes; `record` is [`KEY`]'s text. A button that was off stays so.
/// Without a record the panel is of a version before the grey buttons, where all are on.
pub fn changed(record: Option<&str>, design: Design) -> Vec<(String, Cell)> {
    let on = |e: &str| match design {
        Design::Rated => true,
        Design::Changed => !is_fix(e),
        Design::Other => false,
    };
    let known: Vec<&str> = match record {
        Some(r) => r
            .split(' ')
            .filter(|e| e.starts_with(char::is_alphabetic))
            .collect(),
        None => switched(&LAYOUT).collect(),
    };
    // **Make it** checks the design first, so it works for each one that is not known to be large.
    let page = design != Design::Rated || known.contains(&ASK_ENTRY);
    let others = known.into_iter().filter(|e| *e != ASK_ENTRY);
    let mut out: Vec<(String, Cell)> = others.flat_map(|e| cells([e], on(e))).collect();
    out.extend(cells([ASK_ENTRY], page));
    out
}
