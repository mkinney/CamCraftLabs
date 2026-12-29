//! The tabs All and Pour while another design than the checked one is open, and the page of a step into the
//! workspace there (CamCraftLabs#1515). `changed` writes the rest of the panel (stale.rs) and has no fuel left
//! for these long tables, so a second `design.changed` listener draws them: no row of the check on another
//! design ([`page`]), and all of them again on the checked one ([`back`]). The step into the workspace writes
//! its page over the panel ([`entered`]) and does not clear it: a cleared row loses its id and indent, which
//! cost too much fuel to give back.
//! Provenance: our own code.

use crate::kept::{Failed, first_cells, first_lists, unchecked_cells};
use crate::stale::{FIRST_ROWS, Last, SAY};
use crate::{mold_rows, mold_tab, pour, steps};
use plugin_panel::kept_rows;
use plugin_panel::lines::Tab;
use plugin_panel::{Cell, STATUS, empty_after, overview, rows_of, switch};
use serde_json::Value;

/// The user storage key of the rows of the tabs All and Pour that the check drew.
pub const KEY: &str = "list_rows";
/// The user storage key of how many rows they and the tab Mold have.
pub const COUNTS: &str = "list_counts";
/// The user storage key of the id of the checked design: the second listener reads it, and not the whole
/// record of the check, which costs it more fuel than the tables.
pub const DESIGN: &str = "list_design";

/// The tables that the second listener draws. The rows of the tab Mold have a key of their own (mold_rows.rs).
const LISTS: [&str; 2] = [overview::BIND, pour::BIND];

type Cells = Vec<(String, Cell)>;

/// What the listeners need of the drawn check, for the user storage.
#[derive(Debug, Clone, PartialEq)]
pub struct Keep {
    pub last: Option<Last>,
    pub mold: String,
    /// The values of [`KEY`] and [`COUNTS`]; none when the tables are too long (kept_rows.rs `MOST`).
    pub lists: Option<[String; 2]>,
}

/// [`Keep`] of the drawn `cells` and their record `last`. The page of another design can have more rows than
/// the check, with the tab Mold `tab` or the kept reason `failed`: each table and list is kept with at least
/// so many, and the way back empties them.
pub fn keep(
    cells: &[(String, Cell)],
    last: Option<Last>,
    tab: &Tab,
    failed: Option<&Failed>,
) -> Keep {
    let mut pages = vec![first_cells(tab, None)];
    pages.extend(failed.map(Failed::cells));
    let most = |bind: &str, column: &str| {
        let rows = pages.iter().map(|p| rows_of(p, bind, column));
        rows.max().unwrap_or(0)
    };
    let last = last.map(|mut last| {
        let rows = last.step.len().max(most(steps::BIND, "text"));
        last.step.resize(rows, (false, String::new()));
        for (bind, said) in SAY.iter().zip(&mut last.say) {
            said.resize(said.len().max(most(bind, "label")), String::new());
        }
        last
    });
    let [all, pour] = LISTS.map(|bind| (bind, most(bind, "text")));
    let mold = (mold_tab::BIND, most(mold_tab::BIND, "text"));
    Keep {
        last,
        mold: mold_rows::kept_over(cells, mold.1),
        lists: kept_rows::kept(cells, &[all, pour])
            .map(|rows| [rows, kept_rows::counts(cells, &[all, pour, mold])]),
    }
}

/// The two tables on another design, over those of the check, whose rows `counts` has ([`COUNTS`]'s value).
pub fn page(counts: Option<&str>) -> Cells {
    let mut cells = first_lists();
    kept_rows::under(&mut cells, counts, &LISTS);
    cells
}

/// The two tables of the check again; `kept` is [`KEY`]'s value.
pub fn back(kept: Option<&str>) -> Cells {
    kept_rows::back(kept)
}

/// The whole page of the design `now` names over the panel of the check `last`: [`unchecked_cells`] with
/// nothing of the check under it. `status` is how many rows the status can have, and `noted` its text.
pub fn entered(
    last: &Last,
    (failed, tab, values): (Option<&Failed>, &Tab, Option<&Value>),
    now: &Value,
    (noted, status): (&str, usize),
    counts: Option<&str>,
) -> Cells {
    let mut cells = unchecked_cells(failed, now, tab, Some(noted), values);
    let [fix, all, mold] = [0, 1, 2].map(|k| (SAY[k], "label", last.say[k].len()));
    let step = (steps::BIND, "text", last.step.len().max(FIRST_ROWS));
    empty_after(
        &mut cells,
        &[step, (STATUS, "label", status), fix, all, mold],
    );
    kept_rows::under(&mut cells, counts, &[LISTS[0], LISTS[1], mold_tab::BIND]);
    cells.extend(switch::cells(last.on.split_whitespace(), false));
    cells
}
