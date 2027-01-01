//! A fix of several corners rounds the ones that fit and says which it left and why
//! (CamCraftLabs#461). The corners are tested with `timeline.add`: its reply has the feature and
//! SolidCraft's reason when it does not build, and the plugin deletes the feature and goes on
//! (SolidCraft 0.74.0 `docs/plugin-runtime.md`). They are tested in smaller groups when they fail
//! together, and `solid.fillet` then runs only on corners that were built.
//! Provenance: our own code (docs/decisions/461-partial-corner-fix.md).

use crate::fix;
use crate::room::{Blocked, down};
use crate::text::{tf, tlist, tn};
use machinability::fix::{Outcome, Target};
use serde_json::{Value, json};

/// The most fillets one fix tests. One corner that SolidCraft refuses among 72 takes about 15.
pub const TRIES: usize = 40;

/// The `timeline.add` parameters that test the fillet of `targets` of the part `body`: the feature
/// `solid.fillet` makes, as the design file holds it (SolidCraft 0.60.2
/// `crates/doc/src/document.rs`, `Fillet`).
pub fn test_feature(targets: &[Target], radius: f64, body: &str) -> Value {
    let mut out = feature(targets, radius, body);
    out["feature"]["name"] = json!("Machinability corner test");
    out
}

/// The same fillet without the test's name. For a part in a moved component it is also the fix itself:
/// a recorded feature has its points in the component's own coordinates, as the rating has them
/// (placed.rs), and `solid.fillet` takes them in the design's (frame.rs, CamCraftLabs#1446).
pub fn feature(targets: &[Target], radius: f64, body: &str) -> Value {
    let fillet = fix::fillet(targets, radius, body);
    json!({"feature": {
        "type": "fillet",
        "edges": fillet["edges"],
        "body": fillet["body"],
        "radius": crate::lengths::mm(radius),
        "turn": "auto",
    }})
}

/// Why the feature a command made does not compute, from the command's reply; `None` when it does.
pub fn failed(reply: &Value) -> Option<String> {
    match reply.get("error") {
        None | Some(Value::Null) => crate::fixmore::failing(reply),
        Some(Value::String(why)) => Some(why.clone()),
        Some(other) => Some(other.to_string()),
    }
}

/// Finds the corners that can be rounded together. `attempt` tests one fillet of exactly the given
/// corners and gives SolidCraft's reason when it cannot be built. The corners returned first were
/// built together in one test; the others come with SolidCraft's reason.
pub fn most<E>(
    targets: &[Target],
    tries: usize,
    mut attempt: impl FnMut(&[Target]) -> Result<Option<String>, E>,
) -> Result<(Vec<Target>, Vec<Blocked>), E> {
    let refuse = |t: &Target, why: &str| Blocked {
        number: t.number,
        at: t.at,
        why: tf("corner.fillet_said", &[("reason", &why)]),
        wall: None,
    };
    let (mut kept, mut refused): (Vec<Target>, Vec<Blocked>) = (Vec::new(), Vec::new());
    let mut groups = vec![targets.to_vec()];
    // One try is for the test after the search.
    let (mut left, mut last) = (tries.saturating_sub(1), String::new());
    while let Some(mut group) = groups.pop().filter(|g| !g.is_empty()) {
        if left == 0 {
            let why = tf("corner.stopped", &[("reason", &last), ("n", &tries)]);
            refused.extend(group.iter().map(|t| refuse(t, &why)));
            continue;
        }
        left -= 1;
        let together: Vec<Target> = kept.iter().chain(&group).cloned().collect();
        let Some(why) = attempt(&together)? else {
            kept = together;
            continue;
        };
        if let [one] = group.as_slice() {
            refused.push(refuse(one, &why));
        } else {
            // The corners SolidCraft named go apart from the others; else each half alone.
            let named = fix::named(&why, &group);
            let (bad, good): (Vec<Target>, Vec<Target>) = group
                .iter()
                .cloned()
                .partition(|t| named.contains(&t.number));
            if bad.is_empty() || good.is_empty() {
                let half = group.split_off(group.len() / 2);
                groups.extend([half, group]);
            } else {
                groups.extend([bad, good]);
            }
        }
        last = why;
    }
    // A corner that is built alone but spoils every fillet it shares would cost all the others
    // (seen in SolidCraft: a corner beside a cross hole). So the larger side is tried without it.
    if !kept.is_empty() && refused.len() > kept.len() {
        let others: Vec<Target> = targets
            .iter()
            .filter(|t| refused.iter().any(|b| b.number == t.number))
            .cloned()
            .collect();
        if attempt(&others)?.is_none() {
            let why = tf("corner.together", &[("reason", &last)]);
            refused = kept.iter().map(|t| refuse(t, &why)).collect();
            kept = others;
        }
    }
    kept.sort_by_key(|t| t.number);
    refused.sort_by_key(|b| b.number);
    Ok((kept, refused))
}

/// The corners a fix left, in a few words for the panel's three status rows: "3 at 6 mm wide
/// walls need R3 or less", by wall width, then the ones SolidCraft refused.
pub(crate) fn left_text(left: &[Blocked]) -> String {
    let mut walls: Vec<(String, String, usize)> = Vec::new();
    let mut others: Vec<usize> = Vec::new();
    for b in left {
        let Some(w) = b.wall else {
            others.push(b.number);
            continue;
        };
        let (width, max) = (down(w.width), down(w.max_radius));
        match walls.iter_mut().find(|x| x.0 == width && x.1 == max) {
            Some(x) => x.2 += 1,
            None => walls.push((width, max, 1)),
        }
    }
    let mut parts: Vec<String> = walls
        .iter()
        .map(|(width, max, n)| {
            tn(
                ("corner.narrow.one", "corner.narrow.other"),
                *n,
                &[("width", width), ("max", max)],
            )
        })
        .collect();
    if !others.is_empty() {
        parts.push(tlist(
            ("corner.solidcraft.one", "corner.solidcraft.other"),
            others.len(),
            &[("list", &fix::numbers(&others))],
        ));
    }
    parts.join(", ")
}

/// The panel's status line after a fix that left the corners `left`: "Rounded 8 of 11 corners
/// with R3.9; 3 at 6 mm wide walls need R3 or less, kept as they were. Score 31 → 45. ...".
pub fn status(o: &Outcome, left: &[Blocked]) -> String {
    if left.is_empty() {
        return fix::status(o);
    }
    tn(
        ("fix.rounded_some.one", "fix.rounded_some.other"),
        left.len(),
        &[
            ("corners", &o.corners),
            ("all", &(o.corners + left.len())),
            ("radius", &crate::panel::mm(o.radius)),
            ("left", &left_text(left)),
            ("score", &fix::score(o)),
        ],
    )
}

/// The corners a fix left, for the reply: each finding's number, point and reason.
pub fn left_json(left: &[Blocked]) -> Vec<Value> {
    left.iter()
        .map(|b| json!({"finding": b.number, "at": b.at, "why": b.why}))
        .collect()
}

/// The reply of a fix that rounded at least one corner: [`fix::reply`] with how many corners were
/// chosen, the ones it left (`refused`) and the panel's status line.
pub fn reply(o: &Outcome, left: &[Blocked]) -> Value {
    let mut v = fix::reply(o);
    v["chosen"] = (o.corners + left.len()).into();
    v["refused"] = left_json(left).into();
    v["status"] = status(o, left).into();
    v
}
