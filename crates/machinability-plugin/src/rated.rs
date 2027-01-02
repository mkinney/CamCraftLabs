//! Is the panel's rating the design as it is now? (CamCraftLabs#310). A rating is kept in the
//! plugin's user storage with the design's token and the design's shape: each body's name,
//! volume, area, centre of mass and bounding box from SolidCraft's read-only `inspect.measure`. The token alone
//! cannot say it: SolidCraft gives the design a fresh token on every committed edit call, and
//! the plugin's own `rate` and row-click (`show`) entries are edit calls, so the token stored at
//! rating time can be out of date without any change of shape (SolidCraft 0.60.2
//! `docs/plugins.md`, "Design revisions and notifications"). The shape decides: a row click or
//! any other call that leaves the bodies as they were never makes a rating stale; a change of
//! geometry that changes one of these measures does. A hole, a slot or a pocket that is moved inside a body
//! changes only the centre of mass (CamCraftLabs#1733); a move that is even on both sides of it, as of two
//! equal holes that go apart by the same amount, changes none of them and is not seen. The shape is kept
//! as a short text, its fingerprint: the listener
//! must compare it within SolidCraft's fixed listener budget (CamCraftLabs#384, listen.rs).
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::jaws_line::{self, JawsLine};
use crate::list::model_file;
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// The fields of an `inspect.measure` reply (no `names_only`) that make the shape; serde skips
/// the others without building them.
#[derive(Deserialize)]
struct Measure {
    bodies: Vec<Body>,
}

#[derive(Deserialize)]
struct Body {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    volume_mm3: Option<f64>,
    #[serde(default)]
    area_mm2: Option<f64>,
    /// Exact, in mm; none for a body that is not closed.
    #[serde(default)]
    center_of_mass: Option<[Option<f64>; 3]>,
    #[serde(default)]
    bbox: Option<Bbox>,
}

#[derive(Deserialize)]
struct Bbox {
    #[serde(default)]
    min: Vec<Option<f64>>,
    #[serde(default)]
    max: Vec<Option<f64>>,
}

/// The steps of a millimetre (mm^2, mm^3) that a measure is rounded to.
const STEPS: f64 = 1e4;

/// The steps of a millimetre that the centre of mass is rounded to. A small hole moves the centre of a
/// large plate by little: a D2 hole that goes 0.01 mm aside in a plate of 200 x 200 mm by 8e-7 mm.
const CENTRE_STEPS: f64 = 1e7;

/// A measure rounded so that the same shape always gives the same text: a whole number of `steps` of a
/// unit; `-` for no number.
fn q(out: &mut String, x: Option<f64>, steps: f64) {
    match x {
        Some(x) if x.is_finite() => out.push_str(&((x * steps).round() as i64).to_string()),
        _ => out.push('-'),
    }
    out.push(',');
}

/// The design's shape from the reply text of `inspect.measure` (no `names_only`): for each body
/// its name, volume, area, centre of mass and bounding box, rounded, in one line. The fixture bodies the plugin
/// draws (CamCraftLabs#1085, `machinability::jaws::prefix`) are not the design's shape: drawing
/// the jaws or taking them away never makes a rating stale. `None` when the reply has no
/// bodies list. Two designs have the same fingerprint exactly when they have the same shape.
pub fn fingerprint(measure: &str) -> Option<String> {
    shape(measure).map(|s| s.fingerprint)
}

/// The design's shape: its fingerprint, and beside it the fixture bodies (the jaws, CamCraftLabs#1085),
/// each written as a body in the fingerprint is. One read of the `inspect.measure` reply gives both,
/// within the listener's fixed budget (CamCraftLabs#1546).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shape {
    pub fingerprint: String,
    pub fixtures: Vec<String>,
}

/// Whether `body`, one of [`Shape::fixtures`], has the name `name`.
pub fn is_body(body: &str, name: &str) -> bool {
    let head = json!(name).to_string();
    body.strip_prefix(&head)
        .is_some_and(|rest| rest.starts_with(':'))
}

/// The shape from [`fingerprint`]'s reply.
pub fn shape(measure: &str) -> Option<Shape> {
    let m: Measure = serde_json::from_str(measure).ok()?;
    let mut shape = Shape::default();
    for b in &m.bodies {
        let fixture = b
            .name
            .as_deref()
            .is_some_and(|n| n.starts_with(machinability::jaws::prefix()));
        let mut own = String::new();
        let out = if fixture {
            &mut own
        } else {
            &mut shape.fingerprint
        };
        out.push_str(&serde_json::to_string(&b.name).ok()?);
        out.push(':');
        q(out, b.volume_mm3, STEPS);
        q(out, b.area_mm2, STEPS);
        for x in b.center_of_mass.iter().flatten() {
            q(out, *x, CENTRE_STEPS);
        }
        if let Some(bbox) = &b.bbox {
            for x in bbox.min.iter().chain(&bbox.max) {
                q(out, *x, STEPS);
            }
        }
        out.push(';');
        if fixture {
            shape.fixtures.push(own);
        }
    }
    Some(shape)
}

/// What the plugin stores as a design's rating: the token and the shape's fingerprint of the
/// design that the panel shows, the status line that goes with it and the language of the panel.
pub fn record(token: &Value, fingerprint: Option<String>, status: &str) -> Value {
    json!({"token": token, "fingerprint": fingerprint, "status": status,
        "language": crate::text::language()})
}

/// The language of the rating of the design `token` names, and so of its kept panel
/// (CamCraftLabs#1504); English for a rating of an older version, none without a rating.
pub fn language(ratings: Option<&Value>, token: &Value) -> Option<String> {
    let rated = of_design(ratings, token)?;
    let tag = rated.get("language").and_then(Value::as_str);
    Some(tag.map_or_else(crate::language::english, String::from))
}

/// `record` with what the listener needs to show the rating again: the two rows on top
/// (steps.rs `top`) and the design's data that the rating used ([`data`]).
pub fn with_top(mut record: Value, top: [String; 2], data: Option<String>) -> Value {
    record["top"] = json!(top);
    record["data"] = json!(data);
    record
}

/// The plugin's data in the design (the requirement, the intent and the confirmed threads) as a
/// short text, from the reply of `storage.get`: another text is a design that no longer asks for
/// what was checked. `None` when the reply does not read.
pub fn data(reply: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        document: Value,
    }
    let doc = serde_json::from_str::<Reply>(reply).ok()?.document;
    let empty = doc.is_null() || doc.as_object().is_some_and(|m| m.is_empty());
    let text = if empty {
        String::new()
    } else {
        doc.to_string()
    };
    Some(format!("{:016x}", crate::list::fnv(&text)))
}

/// Whether the design still asks for what the rating used: `now` gives its [`data`]. A rating of
/// an older version has none stored, and its panel has no answer that could be wrong.
pub fn same_data(stored: Option<&str>, now: impl FnOnce() -> Option<String>) -> bool {
    stored.is_none_or(|s| now().as_deref() == Some(s))
}

/// The stored fingerprint, or `None` for a rating stored without one (an older plugin version,
/// or a design SolidCraft could not measure).
pub fn stored_fingerprint(rated: &Value) -> Option<&str> {
    rated.get("fingerprint").and_then(Value::as_str)
}

/// Whether the stored rating is of the design whose fingerprint is `now`.
pub fn is_current(rated: &Value, now: Option<&str>) -> bool {
    matches!((stored_fingerprint(rated), now), (Some(a), Some(b)) if a == b)
}

/// The ratings the plugin keeps, one per open design, the latest last.
pub const KEEP_DESIGNS: usize = 8;

/// The id of the design a token names (`document_id`), when it names one.
pub fn design_id(token: &Value) -> Option<String> {
    token
        .get("document_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

/// `token` with no revision: the design only. A fix stores its rating so, because the token
/// SolidCraft gives the design when it commits the fix is not known yet (the shape decides).
pub fn design_only(token: &Value) -> Value {
    json!({"document_id": design_id(token), "revision": null})
}

/// The rating of the design `token` names, from the stored ratings (user storage `ratings`:
/// `{"order": [ids], "designs": {id: record}, "files": {id: panel file}}`). A rating that failed is stored as `null`: the
/// design then has none.
pub fn of_design(ratings: Option<&Value>, token: &Value) -> Option<Value> {
    let id = design_id(token)?;
    ratings?
        .get("designs")?
        .get(&id)
        .filter(|r| !r.is_null())
        .cloned()
}

/// The stored ratings with `record` as the rating of the design `token` names; the oldest
/// designs are dropped beyond [`KEEP_DESIGNS`]. A token without a design id changes nothing. A plugin
/// can delete no file, so a new design takes the panel file of the one that it pushes out: the work
/// folder has at most one panel for each kept design, and never an empty one (CamCraftLabs#1632).
pub fn with_rating(ratings: Option<&Value>, token: &Value, record: Value) -> Value {
    let mut order: Vec<String> = ratings
        .and_then(|r| r.get("order"))
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let mut designs = ratings
        .and_then(|r| r.get("designs"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    // A record of an older version names no files: each had the name made from its design's id.
    let mut files: Map<String, Value> = order
        .iter()
        .map(|id| (id.clone(), json!(file_of(ratings, id))))
        .collect();
    if let Some(id) = design_id(token) {
        order.retain(|o| *o != id);
        order.push(id.clone());
        designs.insert(id.clone(), record);
        let mut free = None;
        while order.len() > KEEP_DESIGNS {
            let old = order.remove(0);
            designs.remove(&old);
            free = files.remove(&old).or(free);
        }
        let new = || free.unwrap_or_else(|| json!(model_file(&id)));
        files.entry(id.clone()).or_insert_with(new);
    }
    json!({"order": order, "designs": designs, "files": files})
}

/// The panel file of the kept design `id`.
fn file_of(ratings: Option<&Value>, id: &str) -> String {
    let named = ratings.and_then(|r| r.get("files")?.get(id)?.as_str());
    named.map_or_else(|| model_file(id), String::from)
}

/// The work-folder file of the panel of the design `token` names: its own, or the one that it gets when
/// its rating is kept ([`with_rating`]).
pub fn panel_file(ratings: Option<&Value>, token: &Value) -> Option<String> {
    let id = design_id(token)?;
    let kept = with_rating(ratings, token, Value::Null);
    Some(file_of(Some(&kept), &id))
}

/// The stored ratings with `status` as what the panel of the design `token` names said last, which the
/// listener shows again (CamCraftLabs#1546); `None` when the design has no rating. `jaws` goes with
/// it when `status` is its line (jaws_line.rs). The shape and the token stay those of the rating.
pub fn with_status(
    ratings: &Value,
    token: &Value,
    status: &str,
    jaws: Option<&JawsLine>,
) -> Option<Value> {
    let id = design_id(token)?;
    let mut all = ratings.clone();
    let rated = all.get_mut("designs")?.get_mut(&id)?.as_object_mut()?;
    rated.insert("status".into(), status.into());
    rated.insert("jaws".into(), json!(jaws_line::of(status, jaws)));
    Some(all)
}

/// The reply of a row fix refused because the shape changed after the rating: nothing is
/// applied, and the status goes to the panel (CamCraftLabs#310: never a silent no-op), so the
/// call succeeds instead of failing (SolidCraft drops the panel updates of a failed call).
pub fn stale_refusal() -> Value {
    json!({"applied": false, "corners": 0, "stale": true, "status": crate::text::t("error.stale_row")})
}

/// The row a panel fix button acts on: the row of the button's own event (SolidCraft puts the
/// findings table's last pick in `row`, `docs/plugins.md` "Panels"), else the row the plugin
/// stored at the last click (`show`), for a call without an event. A row that names no finding (a
/// sentence of the list, a way to fix the chosen row, the checks, a line of the Make it page) can be
/// the last pick too; a click on it leaves the stored row as it was, so the stored one counts.
pub fn row(params: &Value, stored: Option<String>) -> Option<String> {
    params
        .get("row")
        .and_then(Value::as_str)
        .filter(|r| !r.is_empty() && !names_no_finding(r))
        .map(String::from)
        .or(stored.filter(|r| !r.is_empty()))
}

/// Whether `row` is a row of this panel that names no finding.
fn names_no_finding(row: &str) -> bool {
    crate::list::is_info_row(row)
        || row == crate::list::CHECKS_ROW
        || crate::ways::picked(row).is_some()
        || crate::other_sides::picked(row).is_some()
        || crate::make_it::line_of(row).is_some()
}
