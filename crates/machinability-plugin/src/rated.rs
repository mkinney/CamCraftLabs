//! Is the panel's rating the design as it is now? (CamCraftLabs#310). A rating is kept in the
//! plugin's user storage with the design's token and the design's shape: each body's name,
//! volume, area and bounding box from SolidCraft's read-only `inspect.measure`. The token alone
//! cannot say it: SolidCraft gives the design a fresh token on every committed edit call, and
//! the plugin's own `rate` and row-click (`show`) entries are edit calls, so the token stored at
//! rating time can be out of date without any change of shape (SolidCraft 0.60.2
//! `docs/plugins.md`, "Design revisions and notifications"). The shape decides: a row click or
//! any other call that leaves the bodies as they were never makes a rating stale; a change of
//! geometry that changes a body's volume, area or bounding box does (moving a slot inside a body
//! may change none of them).
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use serde_json::{Value, json};

/// The panel's status line for a fresh rating.
pub const RATED: &str = "Rated the design as it is now.";
/// The panel's status line when the shape changed after the rating.
pub const STALE: &str = "The design has changed since this rating: press Rate again.";
/// The refusal of a row fix when the shape changed after the rating.
pub const STALE_ROW: &str =
    "the design has changed since it was rated; press Rate again and click the corner";

/// Rounds a measure so that the same shape always gives the same text: 1e-4 mm, mm^2, mm^3.
fn q(v: Option<&Value>) -> Value {
    match v.and_then(Value::as_f64) {
        Some(x) if x.is_finite() => json!(format!("{:.4}", x)),
        _ => Value::Null,
    }
}

/// The design's shape from the reply of `inspect.measure` (no `names_only`): for each body its
/// name, volume, area and bounding box, rounded. `None` when the reply has no bodies list.
pub fn shape(measure: &Value) -> Option<Value> {
    let bodies = measure.get("bodies")?.as_array()?;
    let corner = |b: &Value, k: &str| -> Value {
        let p = b
            .get("bbox")
            .and_then(|x| x.get(k))
            .and_then(Value::as_array);
        match p {
            Some(p) => Value::Array(p.iter().map(|c| q(Some(c))).collect()),
            None => Value::Null,
        }
    };
    let list: Vec<Value> = bodies
        .iter()
        .map(|b| {
            json!({
                "name": b.get("name").cloned().unwrap_or(Value::Null),
                "volume": q(b.get("volume_mm3")),
                "area": q(b.get("area_mm2")),
                "min": corner(b, "min"),
                "max": corner(b, "max"),
            })
        })
        .collect();
    Some(Value::Array(list))
}

/// What the plugin stores as `rated`: the token and shape of the design that the panel shows,
/// and the status line that goes with it.
pub fn record(token: &Value, shape: Option<Value>, status: &str) -> Value {
    json!({"token": token, "shape": shape.unwrap_or(Value::Null), "status": status})
}

/// The stored shape, or `None` for a rating stored without one (an older plugin version, or a
/// design SolidCraft could not measure).
fn stored_shape(rated: &Value) -> Option<&Value> {
    rated.get("shape").filter(|s| !s.is_null())
}

/// Whether the stored rating is of the design whose shape is `now`.
pub fn is_current(rated: &Value, now: Option<&Value>) -> bool {
    matches!((stored_shape(rated), now), (Some(a), Some(b)) if a == b)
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

/// The `changed` listener's reply and the panel's new status line, from the stored ratings of
/// every design and the design the panel shows (`shown`, its id): another design, or a design
/// with no rating, says so in a whole sentence (CamCraftLabs#309). The listener cannot draw the
/// other design's rating itself: SolidCraft gives it 1,000,000 fuel and 100 ms and merges only
/// its `set-data` (`docs/plugins.md`, "invalidation listeners").
pub fn freshness_of(
    ratings: Option<&Value>,
    shown: Option<&str>,
    token: &Value,
    measure: impl FnOnce() -> Option<Value>,
) -> (Value, Option<String>) {
    let id = design_id(token);
    if let (Some(id), Some(shown)) = (id.as_deref(), shown)
        && id != shown
    {
        let rated = of_design(ratings, token).is_some();
        return (
            json!({"rated": rated, "state": "other_design"}),
            Some(OTHER_DESIGN.into()),
        );
    }
    match of_design(ratings, token) {
        Some(rated) => freshness(&rated, token, measure),
        None if design_id(token).is_some() => (
            json!({"rated": false, "state": "not_rated"}),
            Some(NOT_RATED_YET.into()),
        ),
        None => (json!({"rated": false}), None),
    }
}

/// The `changed` listener's reply and the panel's new status line (none: leave the panel as it
/// is). `token` is the design's token now; `measure` gives its shape and is called only when
/// the token is not the stored one.
pub fn freshness(
    rated: &Value,
    token: &Value,
    measure: impl FnOnce() -> Option<Value>,
) -> (Value, Option<String>) {
    if token.get("revision").is_some_and(|r| !r.is_null()) && rated.get("token") == Some(token) {
        return (json!({"rated": true, "stale": false}), None);
    }
    if is_current(rated, measure().as_ref()) {
        // The same shape under a new token (a row click, a rating, a fix, an undo and redo):
        // the panel shows its own status again, in case an edit in between marked it stale.
        let status = rated.get("status").and_then(Value::as_str).unwrap_or(RATED);
        return (
            json!({"rated": true, "stale": false}),
            Some(status.to_string()),
        );
    }
    (json!({"rated": true, "stale": true}), Some(STALE.into()))
}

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
