//! Make Parametric as a SolidCraft plugin (CamCraftLabs#742): finds the plain numbers in the open
//! design's feature inputs and sketch dimensions, groups equal numbers of one kind (every 6.6
//! hole diameter, every 2 mm fillet radius), proposes a name for each group from the feature
//! type and field (`m6_clearance`, `fillet_radius`, `pocket_depth`, `plate_length`), and on
//! Apply makes the ticked groups parameters and sets their inputs to them, in one undo step.
//! No AI, no network, no files.
//!
//! How it reads the design: `parameters.list` lists every model parameter (each feature input
//! and each driving sketch dimension is one), `document.inspect` gives the features' types,
//! `sketch.inspect` each sketch dimension's kind, and `timeline.inspect` an extrude's operation
//! (scan.rs). How it writes: `parameters.add` per new parameter, then `parameters.change`
//! with every input of the chosen groups (plan.rs). None of these needs a permission group.
//!
//! Everything but the host calls is plain Rust here and tested natively; `component` (built for
//! wasm32 only) is the glue to SolidCraft's WIT contract (the machinability plugin's wit/).
//! Provenance: our own code; the SolidCraft plugin API is SolidCraft's `docs/plugins.md` and
//! `crates/craft-plugin/wit/plugin.wit` (Apache-2.0), commands as of v0.67.0.

pub mod group;
pub mod manifest;
pub mod names;
pub mod panel;
pub mod plan;
pub mod scan;
pub mod skip;
pub mod state;
pub mod text;

#[cfg(target_arch = "wasm32")]
mod component;

use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

/// The most features a scan reads.
pub const MAX_FEATURES: usize = 20_000;
/// The most [`detail_calls`] of a run. With [`MAX_APPLY`] and the dozen other calls of an Apply
/// it stays below the 256 calls that SolidCraft allows a run ([`manifest::HOST_CALLS`]).
pub const MAX_DETAILS: usize = 110;
/// The most left-out inputs and features that a scan reply lists one by one; it counts them all.
/// SolidCraft takes no reply over 1 MiB from a plugin.
pub const MAX_SKIPPED: usize = 500;
/// The most parameters one Apply makes (one `parameters.add` each).
pub const MAX_APPLY: usize = 120;

/// The sketches that SolidCraft evaluated and that have a constraint, by feature id, from a
/// `document.inspect` reply with `sketch_counts`; `None` when the reply lists no sketches.
fn sketches_to_read(doc: &Value) -> Option<HashSet<u64>> {
    let rows = doc.get("sketches")?.as_array()?;
    Some(
        rows.iter()
            .filter(|s| s.get("constraints").and_then(Value::as_u64) != Some(0))
            .filter_map(|s| s.get("id")?.as_u64())
            .collect(),
    )
}

/// The calls a scan makes after `document.inspect`: (command, parameters), one per sketch of
/// `doc` that can have a dimension, then one per extrude, at most [`MAX_DETAILS`]. The sketches
/// are first: a dimension of a sketch that is not read is left out of the scan, while an extrude
/// that is not read only gets a plainer name.
pub fn detail_calls(doc: &Value) -> Vec<(&'static str, Value)> {
    let features = scan::features(doc);
    let read = sketches_to_read(doc);
    let sketches = features
        .iter()
        .filter(|f| scan::is_sketch(&f.kind) && read.as_ref().is_none_or(|r| r.contains(&f.id)))
        .map(|f| ("sketch.inspect", json!({"sketch": f.id})));
    let extrudes = features
        .iter()
        .filter(|f| !scan::is_sketch(&f.kind) && scan::is_extrude(&f.kind))
        .map(|f| ("timeline.inspect", json!({"feature": f.id})));
    sketches.chain(extrudes).take(MAX_DETAILS).collect()
}

/// The groups of a design, from the replies of its scan: `document.inspect`, the replies of
/// [`detail_calls`] (in any order) and `parameters.list`.
pub fn scan_replies(doc: &Value, details: &[Value], list: &Value) -> Vec<group::Group> {
    let features = scan::features(doc);
    let dims = scan::sketch_dims(details);
    let ops = scan::operations(details);
    let inputs = scan::inputs(list, &features, &dims, &ops);
    group::groups(&inputs, &scan::taken_names(list))
}

/// What the scan of a design leaves out and why, from the same replies as [`scan_replies`].
pub fn skipped_replies(doc: &Value, details: &[Value], list: &Value) -> Vec<skip::Skip> {
    let features = scan::features(doc);
    let names: HashSet<&str> = details
        .iter()
        .filter_map(|d| d.get("name").and_then(Value::as_str))
        .collect();
    // A sketch with no constraint was not asked for: it has no dimension, so nothing is lost.
    let empty: HashSet<u64> = doc
        .get("sketches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|s| s.get("constraints").and_then(Value::as_u64) == Some(0))
        .filter_map(|s| s.get("id")?.as_u64())
        .collect();
    let unread: HashSet<&str> = features
        .iter()
        .filter(|f| scan::is_sketch(&f.kind))
        .filter(|f| !names.contains(f.name.as_str()) && !empty.contains(&f.id))
        .map(|f| f.name.as_str())
        .collect();
    skip::skipped(list, &features, &scan::sketch_dims(details), &unread)
}

/// The reply of a scan: the groups as agents read them, and what was left out and why.
pub fn scan_reply(groups: &[group::Group], skipped: &[skip::Skip]) -> Value {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for s in skipped {
        *counts.entry(s.reason.code()).or_default() += 1;
    }
    json!({
        "groups": groups.iter().map(|g| {
            let mut v = g.to_json();
            v["used_by"] = json!(g.owners());
            v
        }).collect::<Vec<_>>(),
        "ticked": groups.iter().filter(|g| g.ticked).count(),
        "inputs": groups.iter().map(|g| g.members.len()).sum::<usize>(),
        "skipped": skipped.iter().take(MAX_SKIPPED).map(skip::Skip::to_json).collect::<Vec<_>>(),
        "skipped_counts": counts,
        "status": panel::scanned(groups),
    })
}
