//! Is the panel's rating the design as it is now? (CamCraftLabs#310). A rating is kept in the
//! plugin's user storage with the design's token and the design's shape: each body's name,
//! volume, area and bounding box from SolidCraft's read-only `inspect.measure`. The token alone
//! cannot say it: SolidCraft gives the design a fresh token on every committed edit call, and
//! the plugin's own `rate` and row-click (`show`) entries are edit calls, so the token stored at
//! rating time can be out of date without any change of shape (SolidCraft 0.60.2
//! `docs/plugins.md`, "Design revisions and notifications"). The shape decides: a row click or
//! any other call that leaves the bodies as they were never makes a rating stale; a change of
//! geometry that changes a body's volume, area or bounding box does (moving a slot inside a body
//! may change none of them). The shape is kept as a short text, its fingerprint: the listener
//! must compare it within SolidCraft's fixed listener budget (CamCraftLabs#384, listen.rs).
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use serde::Deserialize;
use serde_json::{Value, json};

/// The panel's status line for a fresh rating.
pub const RATED: &str = "Rated the design as it is now.";
/// The panel's status line when the shape changed after the rating.
pub const STALE: &str = "The design has changed since this rating: press Rate again.";
/// The refusal of a row fix when the shape changed after the rating.
pub const STALE_ROW: &str =
    "the design has changed since it was rated; press Rate again and click the corner";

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

/// A measure rounded so that the same shape always gives the same text: 1e-4 mm, mm^2, mm^3,
/// written as a whole number of those units; `-` for no number.
fn q(out: &mut String, x: Option<f64>) {
    match x {
        Some(x) if x.is_finite() => out.push_str(&((x * 1e4).round() as i64).to_string()),
        _ => out.push('-'),
    }
    out.push(',');
}

/// The design's shape from the reply text of `inspect.measure` (no `names_only`): for each body
/// its name, volume, area and bounding box, rounded, in one line. `None` when the reply has no
/// bodies list. Two designs have the same fingerprint exactly when they have the same shape.
pub fn fingerprint(measure: &str) -> Option<String> {
    let m: Measure = serde_json::from_str(measure).ok()?;
    let mut out = String::new();
    for b in &m.bodies {
        out.push_str(&serde_json::to_string(&b.name).ok()?);
        out.push(':');
        q(&mut out, b.volume_mm3);
        q(&mut out, b.area_mm2);
        if let Some(bbox) = &b.bbox {
            for x in bbox.min.iter().chain(&bbox.max) {
                q(&mut out, *x);
            }
        }
        out.push(';');
    }
    Some(out)
}

/// What the plugin stores as a design's rating: the token and the shape's fingerprint of the
/// design that the panel shows, and the status line that goes with it.
pub fn record(token: &Value, fingerprint: Option<String>, status: &str) -> Value {
    json!({"token": token, "fingerprint": fingerprint, "status": status})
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

/// The panel's status line on a design that has no rating of its own (CamCraftLabs#309: another
/// open design, or one never rated). The listener may not rate it itself: SolidCraft runs it
/// read-only, within 100 ms (`docs/plugins.md`, "Design revisions and notifications").
pub const NOT_RATED_YET: &str =
    "This design is not rated yet: press Rate again at the top of this panel.";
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
/// `{"order": [ids], "designs": {id: record}}`). A rating that failed is stored as `null`: the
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
/// designs are dropped beyond [`KEEP_DESIGNS`]. A token without a design id changes nothing.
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
    if let Some(id) = design_id(token) {
        order.retain(|o| *o != id);
        order.push(id.clone());
        designs.insert(id, record);
        while order.len() > KEEP_DESIGNS {
            let old = order.remove(0);
            designs.remove(&old);
        }
    }
    json!({"order": order, "designs": designs})
}

/// The designs whose ratings `before` kept and `after` no longer keeps (beyond
/// [`KEEP_DESIGNS`]): the plugin empties their panel files in the work folder, so that the folder
/// holds at most one panel per kept rating.
pub fn dropped(before: Option<&Value>, after: &Value) -> Vec<String> {
    let ids = |r: Option<&Value>| -> Vec<String> {
        r.and_then(|r| r.get("order"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    };
    let kept = ids(Some(after));
    ids(before)
        .into_iter()
        .filter(|id| !kept.contains(id))
        .collect()
}

/// The panel's status line when another open design is active than the one the panel shows.
pub const OTHER_DESIGN: &str =
    "The panel shows the rating of another open design: press Rate again to rate this one.";

/// The reply of a row fix refused because the shape changed after the rating: nothing is
/// applied, and the status goes to the panel (CamCraftLabs#310: never a silent no-op), so the
/// call succeeds instead of failing (SolidCraft drops the panel updates of a failed call).
pub fn stale_refusal() -> Value {
    json!({"applied": false, "corners": 0, "stale": true, "status": STALE_ROW})
}

/// The row a panel fix button acts on: the row of the button's own event (SolidCraft puts the
/// findings table's last pick in `row`, `docs/plugins.md` "Panels"), else the row the plugin
/// stored at the last click (`show`), for a call without an event.
pub fn row(params: &Value, stored: Option<String>) -> Option<String> {
    params
        .get("row")
        .and_then(Value::as_str)
        .filter(|r| !r.is_empty())
        .map(String::from)
        .or(stored.filter(|r| !r.is_empty()))
}
