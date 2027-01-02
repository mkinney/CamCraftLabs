//! Tapped holes in the plugin (CamCraftLabs#616): the rating's tap drill proposals ("looks like a
//! tap drill for M5 x 0.8 (3 holes)") in the panel and the reply, the confirmation kept in the
//! design beside the requirement and the machining intent (SolidCraft design storage,
//! `storage@0.1`, key [`KEY`]), and the threads that the design's hole faces name.
//! A confirmation is one click on the panel's **Confirm threads** (entry [`ENTRY`]): every
//! proposal of the rating shown is kept in the design, as one undo step, and the design is rated
//! again with those holes checked as threads. A script names threads in `thread`, or takes them
//! out with `remove`. Plain Rust, tested natively; the host calls are in component/tapped.rs.
//! Provenance: our own code; design storage is SolidCraft's `docs/plugins.md`, "Design storage
//! (`storage@0.1`)", v0.60.2; the face names are its `model.faces` reply.

use crate::faces::ScFace;
use crate::text::{field_error, t, tf};
use machinability::Analysis;
use machinability::brep::Brep;
use machinability::tapped::{FROM_GEOMETRY, NamedThread, key};
use machinability::threads::{self, Tap};
use serde_json::{Value, json};

/// The key of the confirmed threads in the plugin's design document: a list of thread names.
pub const KEY: &str = "tapped";
/// The entry of **Confirm threads**.
pub const ENTRY: &str = "tap-confirm";
/// The `remove` word that takes every confirmation out.
pub const REMOVE_ALL: &str = "all";
/// The user-storage key of the last rating's proposals: the design they are of and the threads.
pub const PROPOSED: &str = "tapped-proposed";

/// The status of a call that changed nothing; `checked`: the check that the panel shows is of the design
/// as it is, so another one would find no tap drill hole either (CamCraftLabs#1498).
pub fn unchanged(change: &Change, checked: bool) -> &'static str {
    t(match change {
        Change::Proposed if checked => "status.threads.none",
        Change::Proposed => "status.threads.nothing",
        _ => "status.threads.unchanged",
    })
}

/// The status after a call that changed the list: the threads that the design keeps `now`. None when
/// the last one was taken out; the new rating stands for itself then.
pub fn checked(now: &[String]) -> Option<String> {
    let threads = now.join(", ");
    (!now.is_empty()).then(|| tf("status.threads.checked", &[("threads", &threads)]))
}

/// The confirmed threads in the plugin's design document (none when it keeps none); an error
/// with what to do when the stored value does not read.
pub fn stored(document: &Value) -> Result<Vec<String>, String> {
    match document.get(KEY) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(a)) => a
            .iter()
            .map(|v| v.as_str().map(|s| s.trim().to_string()))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| bad_store(document)),
        Some(_) => Err(bad_store(document)),
    }
}

fn bad_store(document: &Value) -> String {
    let stored = document.get(KEY).map(Value::to_string).unwrap_or_default();
    tf(
        "error.threads.unreadable",
        &[("stored", &stored), ("all", &REMOVE_ALL)],
    )
}

/// What a call of [`ENTRY`] asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// Confirm every proposal of the rating shown (a panel click, or no field).
    Proposed,
    /// Confirm these threads.
    Add(Vec<String>),
    /// Take these confirmations out.
    Remove(Vec<String>),
    /// Take every confirmation out.
    RemoveAll,
}

fn names(text: &str) -> Result<Vec<String>, String> {
    let out: Vec<String> = text
        .split([',', ';'])
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect();
    for t in &out {
        threads::parse(t)?;
    }
    Ok(out)
}

/// The change the call's `thread` and `remove` fields ask for, checked before anything is stored.
pub fn change(params: &Value) -> Result<Change, String> {
    if crate::options::is_panel_event(params) {
        return Ok(Change::Proposed);
    }
    let field = |k: &str| match params.get(k) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) => Ok(s.trim().to_string()),
        Some(_) => Err(field_error(k, t("error.threads.text"))),
    };
    let (add, remove) = (field("thread")?, field("remove")?);
    match (add.is_empty(), remove.is_empty()) {
        (true, true) => Ok(Change::Proposed),
        (false, true) => Ok(Change::Add(names(&add)?)),
        (true, false) if remove.eq_ignore_ascii_case(REMOVE_ALL) => Ok(Change::RemoveAll),
        (true, false) => Ok(Change::Remove(names(&remove)?)),
        (false, false) => Err(tf("error.not_both", &[("a", &"thread"), ("b", &"remove")])),
    }
}

/// The confirmed threads after `change` (with `proposed`, the rating's proposals), and the
/// document to store when they differ from `document`'s (`None`: nothing to write, no undo step).
pub fn apply(
    document: &Value,
    change: &Change,
    proposed: &[String],
) -> Result<(Vec<String>, Option<Value>), String> {
    let now = stored(document)?;
    let mut want = now.clone();
    let has = |list: &[String], t: &str| list.iter().any(|x| key(x) == key(t));
    match change {
        Change::Proposed | Change::Add(_) => {
            let new = match change {
                Change::Add(t) => t.as_slice(),
                _ => proposed,
            };
            for t in new {
                if !has(&want, t) {
                    want.push(t.clone());
                }
            }
        }
        Change::Remove(t) => want.retain(|x| !has(t, x)),
        Change::RemoveAll => want.clear(),
    }
    if want == now {
        return Ok((now, None));
    }
    let mut doc = match document {
        Value::Object(m) => m.clone(),
        _ => serde_json::Map::new(),
    };
    if want.is_empty() {
        doc.remove(KEY);
    } else {
        doc.insert(KEY.into(), json!(want));
    }
    Ok((want, Some(Value::Object(doc))))
}

/// The rating's proposals: the tap drill matches that are not confirmed.
pub fn proposed(a: &Analysis) -> Vec<String> {
    a.tapped
        .iter()
        .filter(|t| t.from == FROM_GEOMETRY && !t.confirmed)
        .map(|t| t.thread.clone())
        .collect()
}

/// The thread a SolidCraft face name gives, as `M5x0.8`, `1/4-20 UNC` or `Tapped hole M6x1`: the
/// whole name, or two or one of its words, that read as a thread with a standard tap.
pub fn thread_in_name(name: &str) -> Option<String> {
    let words: Vec<&str> = name.split_whitespace().collect();
    let pairs = words.windows(2).map(|w| w.join(" "));
    std::iter::once(name.trim().to_string())
        .chain(pairs)
        .chain(words.iter().map(|w| w.to_string()))
        .find(|c| {
            c.chars().any(|ch| ch.is_ascii_digit())
                && threads::parse(c).is_ok_and(|t| !matches!(t.tap, Tap::Special(_)))
        })
}

/// The threads the design's faces name: each face of the analysis whose SolidCraft face
/// (`matched`, from `faces::match_faces`) has a name that reads as a thread.
pub fn named(brep: &Brep, sc: &[ScFace], matched: &[Option<usize>]) -> Vec<NamedThread> {
    brep.faces
        .iter()
        .zip(matched)
        .filter_map(|(f, m)| {
            let name = sc.get((*m)?)?.name.as_deref()?;
            Some(NamedThread {
                face: f.id,
                thread: thread_in_name(name)?,
            })
        })
        .collect()
}

/// The panel's sentence of the tapped holes, or `None` when the part has none.
pub fn sentence(a: &Analysis) -> Option<String> {
    if a.tapped.is_empty() {
        return None;
    }
    let lines: Vec<&str> = a.tapped.iter().map(|t| t.text.as_str()).collect();
    let id = if proposed(a).is_empty() {
        "rating.threads"
    } else {
        "rating.threads_ask"
    };
    Some(tf(id, &[("holes", &lines.join("; "))]))
}

/// The reply's `tapped`: each group with its holes and whether it was checked.
pub fn reply(a: &Analysis) -> Value {
    json!(a.tapped)
}

/// Puts the tapped holes of a rating in it: the reply's `tapped` and `tapped_proposed`, and the
/// panel's sentence at the end of the rating rows.
pub fn add(rated: &mut crate::Rated) {
    rated.reply[KEY] = reply(&rated.analysis);
    rated.reply["tapped_proposed"] = json!(proposed(&rated.analysis));
    let Some(text) = sentence(&rated.analysis) else {
        return;
    };
    rated.model.rating.push(text);
    let saved = crate::list::Saved::new(rated.model.clone(), t("status.rated"));
    rated.cells = crate::report::screen(&saved);
}

/// The record of the last rating's proposals for the design `id` ([`PROPOSED`]).
pub fn proposed_record(id: Option<&str>, a: &Analysis) -> Value {
    json!({"design": id, "threads": proposed(a)})
}

/// The proposals of `record` when it is of the design `id`, else none: a click confirms only
/// what the panel of that design shows.
pub fn proposed_for(record: Option<&Value>, id: Option<&str>) -> Vec<String> {
    record
        .filter(|r| is_of(Some(r), id))
        .and_then(|r| r.get("threads")?.as_array())
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

/// Whether `record` ([`PROPOSED`]) is of the design `id`.
pub fn is_of(record: Option<&Value>, id: Option<&str>) -> bool {
    let design = record.and_then(|r| r.get("design")?.as_str());
    id.is_some() && design == id
}

/// The entry's input schema: no field confirms every proposal of the rating shown. SolidCraft opens
/// a dialog for each entry with `properties`, so what a script may send stands beside them, and the
/// button confirms at once (CamCraftLabs#1498).
pub fn schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {},
        "x-solidcraft-dialog": false,
        "patternProperties": {
            "^thread$": {"type": "string", "title": t("field.thread"),
                "description": t("field.thread.help")},
            "^remove$": {"type": "string", "title": t("field.thread_remove"),
                "description": tf("field.thread_remove.help", &[("all", &REMOVE_ALL)])}
    }})
}
