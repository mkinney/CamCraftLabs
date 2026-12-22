//! What the panel keeps between clicks, in the plugin's user storage: one signature of all the
//! groups, the tick and name of each group that the user changed, and the id of the design it was
//! made for. A click re-reads the design and takes the kept ticks and names only when every group
//! still has the same inputs with the same numbers and the same proposed name; otherwise the scan
//! is out of date. The proposals are not kept, because a scan makes them again: SolidCraft gives a
//! plugin 64 KiB of user storage, and a record of every group would be over it at about 800 groups.
//! Provenance: our own code (CamCraftLabs#742).

use crate::group::{Group, Namer};
use crate::plan::Refusal;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// The user-storage key of the record.
pub const KEY: &str = "scan";

/// The kept state of a scan.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    /// [`list_sig`] of the groups.
    pub sig: String,
    /// The groups whose name or tick is not the proposed one: (id, name, ticked).
    pub changed: Vec<(String, String, bool)>,
}

/// A 64-bit FNV-1a hash of `parts`, as hex.
fn hash<'a>(parts: impl Iterator<Item = Cow<'a, str>>) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for b in part.bytes().chain([0u8]) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

/// SolidCraft's user-storage limit for a plugin: the compact JSON of all its keys and values,
/// 64 KiB (its `craft-plugin` crate, `MAX_USER_STORAGE_BYTES`, v0.67.0). The plugin keeps one key.
pub const MAX_BYTES: usize = 64 * 1024;

/// The group's kind, value, unit and inputs: equal for the same inputs with the same expressions
/// and the same value in the same unit (CamCraftLabs#799: the same text in another unit is another
/// number).
fn parts(g: &Group) -> impl Iterator<Item = Cow<'_, str>> {
    let kind = [
        Cow::Borrowed(g.class.as_str()),
        Cow::Owned(format!("{:016x}", g.value.to_bits())),
        Cow::Borrowed(g.display.as_str()),
        Cow::Borrowed(g.unit.as_deref().unwrap_or("\u{1}")),
    ];
    let members = g
        .members
        .iter()
        .flat_map(|m| [m.param.as_str(), m.expression.as_str()])
        .map(Cow::Borrowed);
    kind.into_iter().chain(members)
}

/// The signature of one group.
pub fn sig(g: &Group) -> String {
    hash(parts(g))
}

/// The signature of a whole scan: each group's id, proposed name, kind, value, unit and inputs,
/// in order.
pub fn list_sig(groups: &[Group]) -> String {
    hash(groups.iter().flat_map(|g| {
        [
            Cow::Borrowed(g.id.as_str()),
            Cow::Borrowed(g.proposed.0.as_str()),
        ]
        .into_iter()
        .chain(parts(g))
    }))
}

/// The record of `groups`.
pub fn save(groups: &[Group]) -> Value {
    let changed = groups
        .iter()
        .filter(|g| g.name != g.proposed.0 || g.ticked != g.proposed.1);
    json!({"sig": list_sig(groups), "changed": changed.map(|g| json!({
        "id": g.id, "name": g.name, "ticked": g.ticked
    })).collect::<Vec<_>>()})
}

/// The kept state of a record; none for a record of another shape.
pub fn load(v: &Value) -> Option<Kept> {
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(String::from);
    let changed = v.get("changed")?.as_array()?.iter().map(|g| {
        Some((
            text(g, "id")?,
            text(g, "name")?,
            g.get("ticked")?.as_bool()?,
        ))
    });
    Some(Kept {
        sig: text(v, "sig")?,
        changed: changed.collect::<Option<_>>()?,
    })
}

/// The groups left after an Apply (`after`) with the ticks that they had in `before` and the names
/// that the user gave them there: a group whose inputs are the same is the same group. A given name
/// that the design has now (`taken`) is dropped; another group proposed under a given name gets
/// the next free one.
pub fn carry(after: &mut [Group], before: &[Group], taken: &[String]) {
    let old: HashMap<String, &Group> = before.iter().map(|g| (sig(g), g)).collect();
    let mut names: HashSet<String> = taken.iter().cloned().collect();
    let mut given: HashSet<String> = HashSet::new();
    let mut proposed: Vec<&mut Group> = Vec::new();
    for g in after {
        let was = old.get(&sig(g));
        if let Some(was) = was {
            g.ticked = was.ticked;
        }
        match was {
            Some(was) if was.name != was.proposed.0 && !taken.contains(&was.name) => {
                g.name.clone_from(&was.name);
                given.insert(g.name.clone());
            }
            _ => {
                names.insert(g.name.clone());
                proposed.push(g);
            }
        }
    }
    names.extend(given.iter().cloned());
    let mut names = Namer::new(names);
    for g in proposed {
        if given.contains(&g.name) {
            g.name = names.unique(&g.name);
        }
    }
}

/// The record of `groups` for the design `document` (the `document_id` of SolidCraft's design
/// token, CamCraftLabs#799).
pub fn save_in(groups: &[Group], document: Option<&str>) -> Value {
    let mut v = save(groups);
    v["document"] = json!(document);
    v
}

/// The kept state of a record made for the design `document`; none for a record of another
/// design, so a copy of the part is not scanned yet. Without an id on either side nothing says
/// that the record is this design's, so it is none too.
pub fn load_in(v: &Value, document: Option<&str>) -> Option<Kept> {
    if v.get("document").and_then(Value::as_str)? != document? {
        return None;
    }
    load(v)
}

/// True when the record of `groups` fits in the plugin's user storage, as SolidCraft counts it:
/// the small record of [`save`] (one signature and the groups whose tick or name the user changed)
/// with the design's id, so a fresh scan of thousands of groups fits.
pub fn fits(groups: &[Group], document: Option<&str>) -> bool {
    json!({ KEY: save_in(groups, document) }).to_string().len() <= MAX_BYTES
}

/// The groups a direct Apply uses: `fresh` when nothing was kept, `fresh` with the kept ticks and
/// names while the kept scan is current, and [`Refusal::Stale`] when it is not (CamCraftLabs#799:
/// a fresh scan's default ticks would undo what the user unticked).
pub fn for_direct(fresh: Vec<Group>, kept: Option<&Kept>) -> Result<Vec<Group>, Refusal> {
    match kept {
        None => Ok(fresh),
        Some(k) => merge(fresh, k).ok_or(Refusal::Stale),
    }
}

/// `fresh` with the kept ticks and names, or `None` when the design no longer has the groups
/// that were kept (the scan is out of date).
pub fn merge(mut fresh: Vec<Group>, kept: &Kept) -> Option<Vec<Group>> {
    if list_sig(&fresh) != kept.sig {
        return None;
    }
    for (id, name, ticked) in &kept.changed {
        let g = fresh.iter_mut().find(|g| &g.id == id)?;
        g.name.clone_from(name);
        g.ticked = *ticked;
    }
    Some(fresh)
}
