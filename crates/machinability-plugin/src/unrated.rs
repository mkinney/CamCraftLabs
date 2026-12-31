//! The panel of a design without a rating, with what the last press said on it: Show jaws changes the
//! design itself, and its result must stay in sight; so must the reason of a failed check
//! (CamCraftLabs#1498). What was said is about the design as it was then, so it stands only while the design
//! is still so: after an Undo of Show jaws no jaws are drawn, and a design that gets a body is no longer
//! without one (CamCraftLabs#1546). Split from listen.rs to keep each file short.
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::failure::{Plain, rate_cells};
use crate::jaws_line::{self, JawsLine};
use crate::panel::status_len;
use crate::rated::{self, Shape};
use crate::report::{Cell, first};
use crate::text::{language, t};
use machinability::text::with_language;
use plugin_panel::{SAY_ALL, SAY_FIX, STATUS, empty_after};
use serde::Deserialize;
use serde_json::{Value, json};

/// The user storage key of what the last press said on a design without a rating.
pub const SAID: &str = "said";

/// The tables and lists of the panel without a rating, each with the column of its texts.
const LISTS: [(&str, &str); 6] = [
    (STATUS, "label"),
    (SAY_FIX, "label"),
    (SAY_ALL, "label"),
    ("step", "text"),
    ("findings", "text"),
    ("make", "text"),
];

/// [`SAID`]'s value: `text` for the design `token` names, whose shape is `shape`; `jaws` goes with it when
/// it is their line.
pub fn said(token: &Value, text: &str, shape: Option<&Shape>, jaws: Option<&JawsLine>) -> Value {
    json!({"design": rated::design_id(token), "text": text, "language": language(),
        "shape": shape.map(|s| &s.fingerprint), "jaws": jaws_line::of(text, jaws)})
}

/// [`SAID`]'s value after a check of the design `token` names that failed: why, and what to do. The rows of
/// that page and of the one without the reason are counted here: the listener has little fuel to draw both.
pub fn failed(token: &Value, p: &Plain, shape: Option<&Shape>) -> Value {
    json!({"design": rated::design_id(token), "problem": p.problem, "todo": p.todo,
        "language": language(), "shape": shape.map(|s| &s.fingerprint),
        "rows": rows(&rate_cells(p)), "first": rows(&first(t("status.not_rated_yet")))})
}

/// The line that a press said on the design `token` names and that is not about its shape, as of a saved log
/// (CamCraftLabs#1602), from [`SAID`]'s value. The listener runs after the press and says it again, with
/// nothing to measure, while the rating of another design is the current one.
pub fn line_of<'a>(stored: Option<&'a Value>, token: &Value) -> Option<&'a str> {
    let kept = stored?;
    let own = rated::design_id(token).is_some_and(|id| kept["design"] == *id);
    let plain = kept["shape"].is_null() && kept["jaws"].is_null();
    kept["text"].as_str().filter(|_| own && plain)
}

/// Whether what `kept` says is still so on its design. A shape that could not be measured says nothing
/// against it, but jaws must be seen to be there. `shape` is called only when `kept` has a shape.
fn stands(kept: &Value, shape: impl FnOnce() -> Option<Shape>) -> bool {
    let Some(then) = kept["shape"].as_str() else {
        return kept["jaws"].is_null();
    };
    let now = shape();
    let jaws = JawsLine::deserialize(&kept["jaws"]).ok();
    now.as_ref().is_none_or(|s| s.fingerprint == then)
        && jaws.is_none_or(|j| j.is_drawn(now.as_ref()))
}

/// The panel of the design `token` names, which has no rating, with what the last press said on it, from
/// [`SAID`]'s value, in the language that it was said in (CamCraftLabs#1504). `shape` gives the design's
/// shape now, and is called only when a press said something on this design. `none` is the status when no
/// press said anything, or when it is no longer so. The listener cannot clear the panel, so the cells also
/// empty the rows that only the other one of the two pages has.
pub fn unrated(
    stored: Option<&Value>,
    token: &Value,
    shape: impl FnOnce() -> Option<Shape>,
    none: &str,
) -> Vec<(String, Cell)> {
    let id = rated::design_id(token);
    let Some(kept) = stored.filter(|v| id.is_some_and(|id| v["design"] == *id)) else {
        return first(none);
    };
    let so = stands(kept, shape);
    let word = |key: &str| kept[key].as_str();
    let spoken = word("language").unwrap_or_else(|| language());
    if let (Some(problem), Some(todo)) = (word("problem"), word("todo")) {
        let plain = Plain {
            problem: problem.into(),
            todo: todo.into(),
        };
        let (mut cells, other) = if so {
            (with_language(spoken, || rate_cells(&plain)), "first")
        } else {
            (first(none), "rows")
        };
        let other = <[usize; 6]>::deserialize(&kept[other]).unwrap_or_default();
        let left = LISTS.iter().zip(other).map(|(l, rows)| (l.0, l.1, rows));
        empty_after(&mut cells, &left.collect::<Vec<_>>());
        return cells;
    }
    let text = word("text").unwrap_or(none);
    let (mut cells, other) = if so {
        (with_language(spoken, || first(text)), none)
    } else {
        (first(none), text)
    };
    empty_after(&mut cells, &[(STATUS, "label", status_len(other))]);
    cells
}

/// The rows of the status of the page that `stored` ([`SAID`]'s value) makes.
pub fn status_rows(stored: Option<&Value>) -> usize {
    let Some(kept) = stored else { return 0 };
    let reason = kept["rows"][0]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok());
    reason.unwrap_or_else(|| status_len(kept["text"].as_str().unwrap_or_default()))
}

/// How many rows `cells` has in each of [`LISTS`].
fn rows(cells: &[(String, Cell)]) -> [usize; 6] {
    LISTS.map(|(bind, column)| plugin_panel::rows_of(cells, bind, column))
}
