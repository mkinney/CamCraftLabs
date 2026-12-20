//! What the panel keeps between clicks, in the plugin's user storage: each group's tick and name
//! and a signature of its inputs. A click re-reads the design and takes the kept ticks and names
//! only when every group still has the same inputs with the same numbers; otherwise the scan is
//! out of date. Only this small record is kept (SolidCraft gives a plugin 64 KiB of user
//! storage), not the scan itself, with the id of the design it was made for.
//! Provenance: our own code (CamCraftLabs#742).

use crate::group::Group;
use crate::plan::Refusal;
use serde_json::{Value, json};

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

/// A 64-bit FNV-1a hash of the group's kind, value, unit and inputs, as hex: equal for the same
/// inputs with the same expressions and the same value in the same unit (CamCraftLabs#799: the
/// same text in another unit is another number).
pub fn sig(g: &Group) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |s: &str| {
        for b in s.bytes().chain([0u8]) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&g.class);
    eat(&format!("{:016x}", g.value.to_bits()));
    eat(&g.display);
    eat(g.unit.as_deref().unwrap_or("\u{1}"));
    for m in &g.members {
        eat(&m.param);
        eat(&m.expression);
    }
    format!("{h:016x}")
}

/// SolidCraft's user-storage limit for a plugin: the compact JSON of all its keys and values,
/// 64 KiB (its `craft-plugin` crate, `MAX_USER_STORAGE_BYTES`, v0.67.0). The plugin keeps one key.
pub const MAX_BYTES: usize = 64 * 1024;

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

/// The record of `groups` for the design `document` (the `document_id` of SolidCraft's design
/// token, CamCraftLabs#799).
pub fn save_in(groups: &[Group], document: Option<&str>) -> Value {
    let mut v = save(groups);
    v["document"] = json!(document);
    v
}

/// The kept groups of a record made for the design `document`; none for a record of another
/// design, so a copy of the part is not scanned yet. Without an id on either side nothing says
/// that the record is this design's, so it is none too.
pub fn load_in(v: &Value, document: Option<&str>) -> Option<Vec<Kept>> {
    if v.get("document").and_then(Value::as_str)? != document? {
        return None;
    }
    load(v)
}

/// True when the record of `groups` fits in the plugin's user storage, as SolidCraft counts it.
pub fn fits(groups: &[Group], document: Option<&str>) -> bool {
    json!({ KEY: save_in(groups, document) }).to_string().len() <= MAX_BYTES
}

/// The groups a direct Apply uses: `fresh` when nothing was kept, `fresh` with the kept ticks and
/// names while the kept scan is current, and [`Refusal::Stale`] when it is not (CamCraftLabs#799:
/// a fresh scan's default ticks would undo what the user unticked).
pub fn for_direct(fresh: Vec<Group>, kept: Option<&[Kept]>) -> Result<Vec<Group>, Refusal> {
    match kept {
        None => Ok(fresh),
        Some(k) => merge(fresh, k).ok_or(Refusal::Stale),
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
