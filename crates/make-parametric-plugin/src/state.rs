//! What the panel keeps between clicks, in the plugin's user storage: each group's tick and name
//! and a signature of its inputs. A click re-reads the design and takes the kept ticks and names
//! only when every group still has the same inputs with the same numbers; otherwise the scan is
//! out of date. Only this small record is kept (SolidCraft gives a plugin 64 KiB of user
//! storage), not the scan itself.
//! Provenance: our own code (CamCraftLabs#742).

use crate::group::Group;
use serde_json::{Value, json};
use std::collections::HashMap;

/// The user-storage key of the record.
pub const KEY: &str = "scan";

/// One group's kept state.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub id: String,
    pub name: String,
    pub ticked: bool,
    pub sig: String,
}

/// A 64-bit FNV-1a hash of the group's kind and inputs, as hex: equal for the same inputs with
/// the same expressions.
pub fn sig(g: &Group) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |s: &str| {
        for b in s.bytes().chain([0u8]) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&g.class);
    for m in &g.members {
        eat(&m.param);
        eat(&m.expression);
    }
    format!("{h:016x}")
}

/// The record of `groups`.
pub fn save(groups: &[Group]) -> Value {
    json!({"groups": groups.iter().map(|g| json!({
        "id": g.id, "name": g.name, "ticked": g.ticked, "sig": sig(g)
    })).collect::<Vec<_>>()})
}

/// The kept groups of a record; none for a record of another shape.
pub fn load(v: &Value) -> Option<Vec<Kept>> {
    v.get("groups")?
        .as_array()?
        .iter()
        .map(|g| {
            let text = |k: &str| g.get(k).and_then(Value::as_str).map(String::from);
            Some(Kept {
                id: text("id")?,
                name: text("name")?,
                ticked: g.get("ticked")?.as_bool()?,
                sig: text("sig")?,
            })
        })
        .collect()
}

/// The groups left after an Apply (`after`) with the ticks and names that they had in `before`: a
/// group whose inputs are the same is the same group. A name that is taken now stays as proposed.
pub fn carry(after: &mut [Group], before: &[Group], taken: &[String]) {
    let old: HashMap<String, &Group> = before.iter().map(|g| (sig(g), g)).collect();
    for k in 0..after.len() {
        let Some(was) = old.get(&sig(&after[k])) else {
            continue;
        };
        after[k].ticked = was.ticked;
        let free = !taken.contains(&was.name)
            && !after
                .iter()
                .enumerate()
                .any(|(j, g)| j != k && g.name == was.name);
        if free {
            after[k].name.clone_from(&was.name);
        }
    }
}

/// `fresh` with the kept ticks and names, or `None` when the design no longer has the groups
/// that were kept (the scan is out of date).
pub fn merge(mut fresh: Vec<Group>, kept: &[Kept]) -> Option<Vec<Group>> {
    if fresh.len() != kept.len() {
        return None;
    }
    for (g, k) in fresh.iter_mut().zip(kept) {
        if g.id != k.id || sig(g) != k.sig {
            return None;
        }
        g.name.clone_from(&k.name);
        g.ticked = k.ticked;
    }
    Some(fresh)
}
