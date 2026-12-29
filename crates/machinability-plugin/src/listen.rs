//! The `design.changed` listener's own small record and its check (CamCraftLabs#384).
//!
//! SolidCraft runs a listener on a fixed budget that no setting raises: at most 1,000,000 fuel,
//! 16 MiB of memory and 100 ms (SolidCraft `docs/plugins.md`, "Design revisions and
//! notifications"; the failure banner in SolidCraft 0.61.0 names the same 1,000,000). A run's
//! `usage.fuel_consumed` counts the component's instantiation and its entry together: the store
//! gets its fuel before the component is instantiated, and the figure is the budget less what is
//! left when the entry returns (SolidCraft v0.60.2 `crates/craft-plugin-wasm/src/native.rs`,
//! `prepare_store`; `docs/plugin-runtime.md`: "Instantiation and the entry share the same
//! execution budget"). What a run costs differs by machine, and on macOS arm64 starting the
//! plugin is most of it: the whole listener runs of the Linux CI measured 114,148 to 299,521
//! fuel of the 500,000 the step caps them at, and the same component on macOS arm64 (solidcraft-cli 0.60.2
//! and 0.61.0) measured 440,400 to 623,706 of the fixed 1,000,000, a run that measures nothing
//! already using 402,619 (the table and the reproduction:
//! docs/decisions/384-listener-fuel-figures.md). SolidCraft then calls the panel's `describe`
//! before the entry, which must stay cheap (component/panel.rs copies constants; built as JSON
//! it alone took about 700,000 in #389's mock harness, tests/describe.rs). In 0.2.0 the listener
//! read every stored rating and the whole `inspect.measure` reply as JSON trees, and ran out of
//! fuel after Rate and after Fix chosen. Now it reads one small record, kept next to the
//! ratings by every call that stores one, and from `inspect.measure` only the fields of the
//! shape's fingerprint (rated.rs), and only when the design's token is not the rated one. For the
//! rated shape it also reads the plugin's own small data in the design (`storage.get`), because a
//! changed requirement or intent makes the answer old too (CamCraftLabs#1386).
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::failure::Plain;
use crate::on::Design;
use crate::rated;
use crate::report::Cell;
use crate::text::{language, t};
use plugin_panel::{SAY_ALL, SAY_FIX, WIDTH, say_rows, wrap};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The user storage key of the record.
pub const KEY: &str = "listener";

/// The user storage key of what the last press said on a design without a rating.
pub const SAID: &str = "said";

/// The user storage key of the say lines that the panel shows, [`say_of`]'s text: every drawing of the
/// whole panel keeps them (component.rs `redraw`), so they are never those of an earlier step.
pub const SAY: &str = "say";

/// [`SAID`]'s value: `text` for the design `token` names.
pub fn said(token: &Value, text: &str) -> Value {
    json!({"design": rated::design_id(token), "text": text, "language": language()})
}

/// [`SAID`]'s value after a check of the design `token` names that failed: why, and what to do.
pub fn failed(token: &Value, p: &Plain) -> Value {
    json!({"design": rated::design_id(token), "problem": p.problem, "todo": p.todo,
        "language": language()})
}

/// The panel of the design `token` names, which has no rating, with what the last press said on it, from
/// [`SAID`]'s value: Show jaws changes the design itself, and its result must stay in sight; so must the
/// reason of a failed check (CamCraftLabs#1498), in the language that it was said in (#1504). `none` is
/// the status when no press said anything.
pub fn unrated(stored: Option<&Value>, token: &Value, none: &str) -> Vec<(String, Cell)> {
    let id = rated::design_id(token);
    let kept = stored.filter(|v| id.is_some_and(|id| v["design"] == *id));
    let word = |key: &str| kept.and_then(|v| v[key].as_str());
    let spoken = word("language").unwrap_or_else(|| language());
    machinability::text::with_language(spoken, || match (word("problem"), word("todo")) {
        (Some(problem), Some(todo)) => crate::failure::rate_cells(&Plain {
            problem: problem.into(),
            todo: todo.into(),
        }),
        _ => crate::report::first(word("text").unwrap_or(none)),
    })
}

/// What the listener needs, and nothing else: the design the panel shows, the designs that have
/// a rating, and the rating of the shown design.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Listen {
    #[serde(default)]
    pub shown: Option<String>,
    #[serde(default)]
    pub rated: Vec<String>,
    #[serde(default)]
    pub current: Option<Current>,
}

/// The rating of the shown design: its token's revision (none after a fix, whose commit token
/// is not known yet), its shape's fingerprint and its status line.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Current {
    #[serde(default)]
    pub revision: Option<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub status: String,
    /// The status is the line of the drawn jaws: it stands only while a fixture body is there
    /// (CamCraftLabs#1546).
    #[serde(default)]
    pub jaws: bool,
    /// The two rows on top, the answer and the counts (CamCraftLabs#1386); none for a rating of an
    /// older version.
    #[serde(default)]
    pub top: Option<[String; 2]>,
    /// The design's data that the rating used (rated.rs `data`).
    #[serde(default)]
    pub data: Option<String>,
}

/// The stored record from its text (user storage [`KEY`]): an empty record when there is none,
/// `Err` with the reason when the text is there but does not read. The listener then goes on
/// with an empty record (the panel says "not rated yet"), and its caller logs the reason, so a
/// broken record is never a silent "press Check part" (review of CamCraftLabs#389).
pub fn read(text: Option<&str>) -> Result<Listen, String> {
    match text {
        None => Ok(Listen::default()),
        Some(t) => serde_json::from_str(t).map_err(|e| e.to_string()),
    }
}

/// [`read`], with an empty record for one that does not read, after `log` got the line for
/// SolidCraft's plugin log that says why.
pub fn read_or_log(text: Option<&str>, log: impl FnOnce(&str)) -> Listen {
    read(text).unwrap_or_else(|why| {
        log(&format!(
            "machinability: the listener's record does not read ({why}); the design shows as not rated"
        ));
        Listen::default()
    })
}

/// A token's revision as text; `None` for none or `null`.
pub fn revision(token: &Value) -> Option<String> {
    match token.get("revision")? {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

/// The record for the stored ratings (user storage `ratings`, rated.rs `with_rating`) and the
/// id of the design the panel shows.
pub fn record(ratings: Option<&Value>, shown: Option<&str>) -> Listen {
    let designs = ratings.and_then(|r| r.get("designs"));
    let rating = |id: &str| designs.and_then(|d| d.get(id)).filter(|r| !r.is_null());
    let rated = ratings
        .and_then(|r| r.get("order"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|id| rating(id).is_some())
        .map(String::from)
        .collect();
    let current = shown.and_then(rating).map(|r| Current {
        revision: r.get("token").and_then(revision),
        fingerprint: rated::stored_fingerprint(r).map(String::from),
        status: r
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or(t("status.rated"))
            .to_string(),
        jaws: r.get("jaws").and_then(Value::as_bool).unwrap_or(false),
        top: r
            .get("top")
            .and_then(|t| serde_json::from_value(t.clone()).ok()),
        data: r.get("data").and_then(Value::as_str).map(String::from),
    });
    Listen {
        shown: shown.map(String::from),
        rated,
        current,
    }
}

/// The listener's reply and the panel's new status line (none: leave the panel as it is), for
/// the design `token` names. Another design than the panel shows, or a design with no rating,
/// says so in a whole sentence (CamCraftLabs#309); the listener may not rate it itself, as
/// SolidCraft runs it read-only, within 100 ms. `shape` gives the design's shape now and is
/// called only when the token is not the rated one, or the status is the jaws' own: a row click,
/// a rating or a fix is an edit call with a new token, and only a new shape makes the rating stale
/// (CamCraftLabs#310).
pub fn check(
    state: &Listen,
    token: &Value,
    shape: impl FnOnce() -> Option<rated::Shape>,
) -> (Value, Option<String>) {
    let id = rated::design_id(token);
    if let (Some(id), Some(shown)) = (id.as_deref(), state.shown.as_deref())
        && id != shown
    {
        let rated = state.rated.iter().any(|r| r == id);
        return (
            json!({"rated": rated, "state": "other_design"}),
            Some(t("status.other_design").into()),
        );
    }
    let current = state.current.as_ref().filter(|_| id.is_some());
    match current {
        Some(c) => fresh(c, token, shape),
        None if id.is_some() => (
            json!({"rated": false, "state": "not_rated"}),
            Some(t("status.not_rated_yet").into()),
        ),
        None => (json!({"rated": false}), None),
    }
}

fn fresh(
    c: &Current,
    token: &Value,
    shape: impl FnOnce() -> Option<rated::Shape>,
) -> (Value, Option<String>) {
    let now = revision(token);
    if now.is_some() && now == c.revision {
        if !c.jaws {
            // The panel can come back from another design, where it said that it is not of that
            // one (CamCraftLabs#1546): its own status stands again.
            return stand(c, None);
        }
        // The jaws' own line: it stands only while a fixture body is there (CamCraftLabs#1546).
        return stand(c, shape());
    }
    let shape = shape();
    match (
        c.fingerprint.as_deref(),
        shape.as_ref().and_then(|s| s.fingerprint.as_deref()),
    ) {
        // The same shape under a new token (a row click, a rating, a fix, an undo and redo):
        // the panel shows its own status again, in case an edit in between marked it stale.
        (Some(a), Some(b)) if a == b => stand(c, shape),
        _ => (
            json!({"rated": true, "stale": true}),
            Some(t("status.stale").into()),
        ),
    }
}

/// The rated design's own reply with its status: the jaws' line stands only while a fixture body
/// is there, else the rating's plain line says that the design is as it was rated (CamCraftLabs#1546).
/// `shape` is the design's shape now, read only for a jaws-marked status.
fn stand(c: &Current, shape: Option<rated::Shape>) -> (Value, Option<String>) {
    let status = if c.jaws && !shape.is_some_and(|s| s.jaws) {
        t("status.rated")
    } else {
        &c.status
    };
    (
        json!({"rated": true, "stale": false}),
        Some(status.to_string()),
    )
}

/// What the listener writes on the panel: the status line and the two rows on top.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub status: String,
    pub top: Option<[String; 2]>,
}

/// [`check`]'s result with the answer that goes with it (CamCraftLabs#1386): "Ready to make" stands
/// only on the design that was checked. For another design, one that is not rated, and one whose
/// shape or data changed, the top says "Not checked yet"; when the rated design is back, its own
/// answer is too. `data` gives the design's data now (rated.rs `data`) and is called only for the
/// rated shape under a new token.
pub fn shown(
    state: &Listen,
    (mut reply, status): (Value, Option<String>),
    data: impl FnOnce() -> Option<String>,
) -> (Value, Option<Shown>) {
    let Some(mut status) = status else {
        return (reply, None);
    };
    let mut top = Some(crate::steps::unchecked());
    if reply["stale"] == false
        && let Some(c) = &state.current
    {
        if rated::same_data(c.data.as_deref(), data) {
            top.clone_from(&c.top);
        } else {
            reply["stale"] = true.into();
            status = t("status.stale").into();
        }
    }
    (reply, Some(Shown { status, top }))
}

/// [`SAY`]'s value: the rows of the two say lists among `cells`, which the panel shows from now on.
pub fn say_of(cells: &[(String, Cell)]) -> String {
    let rows = |bind: &str| -> Vec<&str> {
        let list = format!("/{bind}/");
        let own = cells.iter().filter(|(path, _)| path.starts_with(&list));
        own.filter_map(|(_, cell)| match cell {
            Cell::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
    };
    json!([rows(SAY_FIX), rows(SAY_ALL)]).to_string()
}

/// The cells of the two say lists that the listener writes over the panel (CamCraftLabs#1498): the
/// lines that the panel drew last (`said`, [`SAY`]'s value) when the design is the rated one, and
/// "Press Check part first" when it is not. Either one empties the rows of the other. A panel of an
/// older version left no lines: its lists stay as they are while the design is the rated one.
fn say_cells(design: Design, said: Option<&str>) -> Vec<(String, Cell)> {
    let said: Option<[Vec<String>; 2]> = said.and_then(|s| serde_json::from_str(s).ok());
    let press = t("step.press");
    let mut out = Vec::new();
    for (k, bind) in [SAY_FIX, SAY_ALL].into_iter().enumerate() {
        match (design, said.as_ref().map(|s| &s[k])) {
            (Design::Rated, Some(rows)) => {
                out.extend(say_rows(bind, rows, wrap(press, WIDTH).len()));
            }
            (Design::Rated, None) => {}
            (Design::Changed | Design::Other, rows) => {
                out.extend(say_rows(bind, &[press], rows.map_or(0, Vec::len)));
            }
        }
    }
    out
}

/// The user storage key of the step's rows that the panel shows, [`step_of`]'s text.
pub const STEP: &str = "step_rows";

/// [`STEP`]'s value: the texts of the step's rows among `cells`, one text with line breaks, which costs the
/// listener little to read.
pub fn step_of(cells: &[(String, Cell)]) -> String {
    let own = |(path, _): &&(String, Cell)| path.starts_with("/step/") && path.ends_with("/text");
    let texts = cells.iter().filter(own).map(|(_, cell)| match cell {
        Cell::Text(text) => text.as_str(),
        _ => "",
    });
    json!(texts.collect::<Vec<_>>().join("\n")).to_string()
}

/// The texts of the step's rows that the listener writes over the panel (CamCraftLabs#1546): on another
/// design none of the old step stays, and the rated design has its own again. `kept` is [`STEP`]'s value;
/// a panel of an older version has none and stays as it is. Only the texts: the row ids and the indents
/// under them do not change.
pub fn step_over(reply: &Value, kept: Option<&str>) -> Vec<(String, Cell)> {
    let kept: Option<String> = kept.and_then(|s| serde_json::from_str(s).ok());
    let (Some(kept), Some(design)) = (kept, design(reply)) else {
        return Vec::new();
    };
    // Broken for an indented row, so that it fits in each one.
    let old = || wrap(t("step.old"), plugin_panel::room(1));
    let rows = kept.split('\n').count();
    let mut texts: Vec<String> = match design {
        Design::Changed => return Vec::new(),
        Design::Rated => kept.split('\n').map(String::from).collect(),
        Design::Other => old(),
    };
    texts.resize(rows.max(old().len()), String::new());
    let texts = texts.into_iter().enumerate();
    texts
        .map(|(k, text)| (format!("/step/{k}/text"), Cell::Text(text)))
        .collect()
}

/// Everything that the listener writes over the drawn panel, from [`shown`]'s result: the status and
/// the two rows on top, the flags of the buttons (`on` is on.rs `KEY`'s text), which go grey when they
/// cannot work on this design and come back with the rated one, and the say lists that go with them
/// (`said` is [`SAY`]'s text).
pub fn over(
    reply: &Value,
    shown: Option<&Shown>,
    on: Option<&str>,
    said: Option<&str>,
) -> Vec<(String, Cell)> {
    let on = on.map(|r| r.trim_matches('"'));
    let mut cells = Vec::new();
    if let Some(shown) = shown {
        cells = crate::panel::status_over(&shown.status, crate::on::status_rows(on));
        if let Some(rows) = &shown.top {
            cells.extend(crate::steps::top_rows(rows));
        }
    }
    if let Some(design) = design(reply) {
        cells.extend(crate::on::changed(on, design));
        cells.extend(say_cells(design, said));
    }
    cells
}

/// What the design is to the panel's buttons, from [`shown`]'s reply; `None` without a design.
pub fn design(reply: &Value) -> Option<Design> {
    match reply["stale"].as_bool() {
        Some(true) => Some(Design::Changed),
        Some(false) => Some(Design::Rated),
        None => reply.get("state").map(|_| Design::Other),
    }
}
