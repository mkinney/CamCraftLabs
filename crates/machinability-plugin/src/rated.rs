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

/// The `changed` listener's reply and the panel's new status line (none: leave the panel as it
/// is). `token` is the design's token now; `measure` gives its shape and is called only when
/// the token is not the stored one.
pub fn freshness(
    rated: &Value,
    token: &Value,
    measure: impl FnOnce() -> Option<Value>,
) -> (Value, Option<String>) {
    if !token.is_null() && rated.get("token") == Some(token) {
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
