//! The tables of the panel while another design than the rated one is open, and the page of a step into the
//! workspace there (CamCraftLabs#1515). `changed` writes the rest of the panel (listen.rs); a second
//! `design.changed` listener, with fuel of its own, draws the long tables: no row of the rating on another
//! design, and all of them again on the rated one. The step into the workspace writes its page over the
//! panel ([`entered`]) and does not clear it: a cleared row loses its id and indent, which cost too much
//! fuel to give back.
//! Provenance: our own code.

use crate::listen::Listen;
use crate::on::{self, Design};
use crate::rated::{Shape, design_id};
use crate::report::{Cell, first};
use crate::text::t;
use crate::unrated::{line_of, status_rows, unrated};
use plugin_panel::kept_rows::{self, is_of};
use plugin_panel::{SAY_ALL, SAY_FIX, STATUS, empty_after, overview, rows_of};
use serde_json::{Value, json};

/// The user storage key of the rows of the tables that the panel shows.
pub const KEY: &str = "list_rows";
/// The user storage key of how many rows they have.
pub const COUNTS: &str = "list_counts";

pub const TABLES: [&str; 3] = ["step", overview::BIND, "make"];
const SAY: [&str; 2] = [SAY_FIX, SAY_ALL];

/// The most cells that a run on a listener's fuel writes for a design without a current check
/// (CamCraftLabs#1600). An earlier check of it can have left any number of rows; so many stay under half of the
/// fuel in every language, and the CI measures it with a list of more than 1,000 rows.
pub const LISTENER_CELLS: usize = 300;

type Cells = Vec<(String, Cell)>;

/// What the listeners need of a drawn panel.
#[derive(Debug, Clone, PartialEq)]
pub struct Keep {
    /// The drawn cells with empty rows after them, as many as the page of another design can write there:
    /// what `changed` keeps of them (listen.rs `say_of`, `step_of`) empties those rows.
    pub cells: Cells,
    /// The values of [`KEY`] and [`COUNTS`]; none when the tables are too long (kept_rows.rs `MOST`).
    pub lists: Option<[String; 2]>,
}

/// [`Keep`] of the drawn `cells`. The page of another design is the first one, or what a press said on it
/// (`said`, unrated.rs).
pub fn keep(cells: &[(String, Cell)], said: Option<&Value>) -> Keep {
    let mut pages = vec![first("")];
    pages.extend(said.map(|said| {
        let of = json!({"document_id": said["design"]});
        unrated(Some(said), &of, || None, "")
    }));
    let most = |bind: &str, column: &str| {
        let rows = pages.iter().map(|p| rows_of(p, bind, column));
        rows.max().unwrap_or(0)
    };
    let tables = TABLES.map(|bind| (bind, most(bind, "text")));
    let mut left: Vec<_> = tables.iter().map(|(b, n)| (*b, "text", *n)).collect();
    left.extend(SAY.map(|bind| (bind, "label", most(bind, "label"))));
    let mut padded = cells.to_vec();
    empty_after(&mut padded, &left);
    Keep {
        cells: padded,
        lists: kept_rows::kept(cells, &tables)
            .map(|rows| [rows, kept_rows::counts(cells, &tables)]),
    }
}

/// The cells of `page` in the tables `binds`, each row at the first level: a row of the rated design that
/// stood there can have another indent.
fn of_tables(page: &[(String, Cell)], binds: &[&str]) -> Cells {
    let mut out = Vec::new();
    let own = |path: &str| binds.iter().any(|bind| is_of(path, bind));
    for (path, cell) in page.iter().filter(|(path, _)| own(path)) {
        if let Some(row) = path.strip_suffix("text") {
            out.push((format!("{row}indent"), Cell::Integer(0)));
        }
        if !path.ends_with("/indent") {
            out.push((path.clone(), cell.clone()));
        }
    }
    out
}

/// What the second listener draws on the design `now` names: the kept tables on the rated design (`rows`,
/// [`KEY`]'s text), and none of their rows on another one, where the tab Fix is `changed`'s. Nothing on the
/// shown design when it has no rating: then `changed` draws them. `on` is on.rs `KEY`'s text.
pub fn heard(
    state: &Listen,
    now: &Value,
    said: Option<&Value>,
    (on, rows, counts): (Option<&str>, Option<&str>, Option<&str>),
) -> Cells {
    let (Some(id), Some(shown)) = (design_id(now), state.shown.as_deref()) else {
        return Vec::new();
    };
    if id == shown && state.current.is_none() {
        return Vec::new();
    }
    let mut out = if id == shown {
        kept_rows::back(rows)
    } else {
        let mut page = of_tables(&first(""), &TABLES[1..]);
        kept_rows::under(&mut page, counts, &TABLES[1..]);
        page
    };
    // What a press said on another design (Show jaws, a reason) can have more rows than `changed` empties.
    let from = on::status_rows(on.map(|r| r.trim_matches('"')));
    // A line that `changed` says again keeps all of its rows.
    let said = said.filter(|said| line_of(Some(said), now).is_none());
    let row = |k| (format!("/{STATUS}/{k}/label"), Cell::Text(String::new()));
    out.extend((from..status_rows(said)).map(row));
    out
}

/// The whole page of the design `now` names, which has the shape `shape`, over the panel of the rated one:
/// `on` is on.rs `KEY`'s text, `say` that of listen.rs `SAY` and `counts` that of [`COUNTS`].
pub fn entered(
    now: &Value,
    said: Option<&Value>,
    shape: impl FnOnce() -> Option<Shape>,
    (on, say, counts): (Option<&str>, Option<&str>, Option<&str>),
) -> Cells {
    let mut page = unrated(said, now, shape, t("status.not_rated_yet"));
    let mut out = of_tables(&page, &TABLES);
    kept_rows::under(&mut out, counts, &TABLES);
    page.retain(|(path, _)| !TABLES.iter().any(|bind| is_of(path, bind)));
    let on = on.map(|r| r.trim_matches('"'));
    let say: Option<[Vec<String>; 2]> = say.and_then(|s| serde_json::from_str(s).ok());
    let [fix, all] = say.unwrap_or_default().map(|rows| rows.len());
    let left = [
        (STATUS, "label", on::status_rows(on)),
        (SAY_FIX, "label", fix),
        (SAY_ALL, "label", all),
    ];
    empty_after(&mut page, &left);
    // After the page's own flag for **Make it**, which says the same.
    page.extend(on::changed(on, Design::Other));
    out.extend(page);
    out
}
