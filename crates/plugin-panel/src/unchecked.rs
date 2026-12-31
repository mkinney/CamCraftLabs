//! The one rule for the panel of a design without a current check (CamCraftLabs#1597): it shows the page that
//! says so and nothing else, in every tab. SolidCraft keeps a panel for each open design, and a listener can
//! write over it but not clear it. The plugin keeps one check, the last: what that one drew says nothing of
//! what stands in the panel of another design that had a check of its own before. So each drawing notes how
//! many rows it left in its design's panel ([`note`]), and the page of an unchecked design empties them and
//! turns every button off that it does not turn on itself ([`only`]).
//! Provenance: our own code.

use crate::rows::{empty_rows, rows_of};
use crate::{Cell, Widget, kept_rows, switch};

/// The user storage key of [`note`]'s text.
pub const KEY: &str = "drawn_rows";

/// The most designs that are noted; the one that was drawn longest ago goes first.
const DESIGNS: usize = 32;

/// A table or list with its column of texts and how many rows of it can stand in a panel.
pub type Rows = Vec<(&'static str, &'static str, usize)>;

/// Every table and list of `layout` once, with its column of texts.
fn tables(layout: &'static [Widget]) -> Rows {
    let mut out = Rows::new();
    for widget in layout {
        let (bind, column) = match widget {
            Widget::Table { bind, .. } => (*bind, "text"),
            Widget::List { bind } => (*bind, "label"),
            _ => continue,
        };
        let bind = bind.trim_start_matches('/');
        if !out.iter().any(|(b, ..)| *b == bind) {
            out.push((bind, column, 0));
        }
    }
    out
}

/// The head of the note of the design `id`: a hash, for the ids are opaque texts.
fn head(id: &str) -> String {
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// The value of [`KEY`] after `cells` were drawn in the panel of the design `id`, over the value `kept`
/// before. With `over` the panel was not cleared first, so the rows that it had can still stand. One text
/// without anything to escape, which costs a listener little to read.
pub fn note(
    kept: Option<&str>,
    id: &str,
    layout: &'static [Widget],
    cells: &[(String, Cell)],
    over: bool,
) -> String {
    let before = rows(kept, id, layout);
    let mut own = head(id);
    for (bind, column, had) in before {
        let now = rows_of(cells, bind, column);
        let rows = if over { now.max(had) } else { now };
        own.push_str(&format!(" {rows}"));
    }
    let kept = kept.unwrap_or_default().trim_matches('"');
    let head = head(id);
    let others = kept.split(';');
    let mut all: Vec<&str> = others
        .filter(|n| !n.is_empty() && !n.starts_with(&head))
        .collect();
    all.push(&own);
    let first = all.len().saturating_sub(DESIGNS);
    format!("\"{}\"", all.split_off(first).join(";"))
}

/// The rows that can stand in the panel of the design `id`; `kept` is [`KEY`]'s value. None of a design that
/// was never drawn.
pub fn rows(kept: Option<&str>, id: &str, layout: &'static [Widget]) -> Rows {
    let mut out = tables(layout);
    let kept = kept.unwrap_or_default().trim_matches('"');
    let head = head(id);
    let own = kept.split(';').find_map(|n| n.strip_prefix(&head));
    let counts = own.unwrap_or_default().split(' ').skip(1);
    for ((.., rows), n) in out.iter_mut().zip(counts) {
        *rows = n.parse().unwrap_or(0);
    }
    out
}

/// Empties the `rows` that stand under `page`. A table that `page` has no row of is left as it is: another
/// listener draws it, or it is not of a check, as the run log. The listener has little fuel, so `page` is read
/// once for all the tables, and not at all for a design that was never drawn.
pub fn under(page: &mut Vec<(String, Cell)>, rows: Rows) {
    under_within(page, rows, usize::MAX);
}

/// [`under`] until `page` has `most` cells, for a run on a listener's fuel (CamCraftLabs#1600): an earlier check
/// can have left any number of rows, and each one costs fuel to empty. A run that used all of it would draw
/// nothing. The rest of a longer list stays, below more empty rows than a screen shows. The table with the fewest rows to empty goes first, so that only the
/// longest one can keep some.
pub fn under_within(page: &mut Vec<(String, Cell)>, rows: Rows, most: usize) {
    if rows.iter().all(|(.., n)| *n == 0) {
        return;
    }
    let mut have: Vec<Option<usize>> = vec![None; rows.len()];
    // The rows of a table stand together: the next cell is mostly of the same one.
    let mut at = 0;
    for (path, _) in page.iter() {
        let own = |(bind, ..): &(&str, &str, usize)| kept_rows::is_of(path, bind);
        if !rows.get(at).is_some_and(own) {
            let Some(other) = rows.iter().position(own) else {
                continue;
            };
            at = other;
        }
        if let (Some((_, column, _)), Some(row)) = (rows.get(at), have.get_mut(at)) {
            *row.get_or_insert(0) += usize::from(path.ends_with(column));
        }
    }
    let left = rows.iter().zip(have);
    let mut left: Vec<_> = left
        .map(|((bind, column, n), had)| (bind, column, had.unwrap_or(*n)..*n))
        .filter(|(.., rows)| !rows.is_empty())
        .collect();
    left.sort_by_key(|(.., rows)| rows.len());
    let all = left.iter().map(|(.., rows)| rows.len()).sum();
    let room = most.saturating_sub(page.len()).min(all);
    page.reserve(room);
    let cells = left
        .into_iter()
        .flat_map(|(bind, column, rows)| empty_rows(bind, column, rows));
    page.extend(cells.take(room));
}

/// Makes `page`, what a design without a current check shows, the only thing that its panel shows: `rows` are
/// those that can stand there ([`rows`]), and each button of `layout` that `page` says nothing of is off.
pub fn only(page: &mut Vec<(String, Cell)>, layout: &'static [Widget], rows: Rows) {
    only_within(page, layout, rows, usize::MAX);
}

/// [`only`] with [`under_within`]: the buttons do not depend on how many rows there are.
pub fn only_within(
    page: &mut Vec<(String, Cell)>,
    layout: &'static [Widget],
    rows: Rows,
    most: usize,
) {
    let said: Vec<&str> = page
        .iter()
        .map(|(p, _)| p.as_str())
        .filter(|p| p.starts_with("/on/"))
        .collect();
    let off: Vec<&str> = switch::switched(layout)
        .filter(|e| !said.contains(&switch::path(e).as_str()))
        .collect();
    page.extend(switch::cells(off, false));
    under_within(page, rows, most);
}

/// The empty texts of the rows of the table `bind` from row `from` on, as many as `rows` has.
pub fn tail(bind: &str, from: usize, rows: &Rows) -> Vec<(String, Cell)> {
    let own = rows.iter().filter(|(b, ..)| *b == bind);
    own.flat_map(|(b, column, n)| empty_rows(b, column, from..*n))
        .collect()
}
