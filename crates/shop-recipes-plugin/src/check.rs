//! Reads SolidCraft's replies when the plugin checks the bodies that it has drawn: their volumes
//! and how near they come to each other. A reply that does not answer the question is a failed
//! check, never a passed one. Provenance: our own code against the replies of `inspect.measure`
//! and `inspect.clearance`, v0.67.0.

use crate::length::number;
use crate::text::tf;
use crate::thing::Pair;
use serde_json::{Value, json};

/// How far a drawn volume may be from the calculated one, as a part of it.
pub const VOLUME_TOLERANCE: f64 = 1e-4;
/// How far a measured gap may be under the wanted one, mm.
pub const GAP_TOLERANCE: f64 = 1e-3;

/// What is wrong with the volumes of an `inspect.measure` reply.
pub fn volumes(reply: &Value, want: &[(String, f64)]) -> Result<(), String> {
    let empty = Vec::new();
    let bodies = reply
        .get("bodies")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    for (name, volume) in want {
        let got = bodies
            .iter()
            .find(|b| b.get("name").and_then(Value::as_str) == Some(name))
            .and_then(|b| b.get("volume_mm3"))
            .and_then(Value::as_f64);
        let good = got.is_some_and(|g| (g - volume).abs() <= VOLUME_TOLERANCE * volume);
        if !good {
            let got = got.map_or_else(|| "-".to_string(), |g| number(g, 2));
            return Err(tf(
                "check.volume",
                &[("body", name), ("got", &got), ("want", &number(*volume, 2))],
            ));
        }
    }
    Ok(())
}

/// The parameters of the `inspect.clearance` call that measures `pair`: every gap under twice the
/// wanted one is listed with its size.
pub fn clearance_call(pair: &Pair) -> Value {
    json!({"pairs": [[pair.a, pair.b]], "clearance": pair.gap * 2.0, "min_volume": 0.0})
}

/// Whether an `inspect.clearance` reply has measured its pair. SolidCraft's kernel gives up at some
/// places of a movement and says so (`unchecked_count`): that is no gap and no collision.
pub fn measured(reply: &Value) -> bool {
    reply.get("unchecked_count").and_then(Value::as_u64) == Some(0)
}

/// Where to measure instead when the kernel gave up at `at`: half a degree and one degree beside it,
/// inside the movement from 0 to `end`.
pub fn beside(at: f64, end: f64) -> Vec<f64> {
    let near = [at - 0.5, at + 0.5, at - 1.0, at + 1.0];
    near.into_iter()
        .filter(|v| (0.0..=end).contains(v))
        .collect()
}

/// The smallest gap of an `inspect.clearance` reply for `pair`, or what is wrong. `at` says where
/// in the movement.
pub fn clearance(reply: &Value, pair: &Pair, at: &str) -> Result<f64, String> {
    let words = [("a", pair.a), ("b", pair.b), ("at", at)];
    let list = |k: &str| reply.get(k).and_then(Value::as_array);
    let count = |k: &str| reply.get(k).and_then(Value::as_u64);
    let (Some(overlaps), Some(near)) = (list("overlaps"), list("near")) else {
        return Err(tf("check.unread", &words));
    };
    if count("unchecked_count") != Some(0) || count("bodies") != Some(2) {
        return Err(tf("check.unread", &words));
    }
    if !overlaps.is_empty() {
        return Err(tf("check.overlap", &words));
    }
    let mut smallest = pair.gap * 2.0;
    for n in near {
        match n.get("distance_mm").and_then(Value::as_f64) {
            Some(d) => smallest = smallest.min(d),
            None => return Err(tf("check.unread", &words)),
        }
    }
    if smallest < pair.gap - GAP_TOLERANCE {
        let (got, want) = (number(smallest, 3), number(pair.gap, 3));
        let mut words = words.to_vec();
        words.extend([("got", got.as_str()), ("want", want.as_str())]);
        return Err(tf("check.near", &words));
    }
    Ok(smallest)
}

/// True when the `parameters.list` reply has a parameter whose name starts with `prefix`.
pub fn has_prefix(list: &Value, prefix: &str) -> bool {
    list.get("parameters")
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .filter_map(|r| r.get("name").and_then(Value::as_str))
                .any(|n| n.starts_with(prefix))
        })
}
