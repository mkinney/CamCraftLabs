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
//! (scan.rs). How it writes: `parameters.add` per new parameter, then `parameters.change` with
//! every input of the chosen groups, 500 at a time (plan.rs). None of these needs a permission group.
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
pub mod tidy;
pub mod tidy_check;

#[cfg(target_arch = "wasm32")]
mod component;

use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The most features a scan reads.
pub const MAX_FEATURES: usize = 20_000;
/// The most [`detail_calls`] of a run. With [`MAX_APPLY`], [`MAX_CHANGE_CALLS`] and the fourteen
/// other calls of an Apply it stays below the 256 calls that SolidCraft allows a run
/// ([`manifest::HOST_CALLS`]).
pub const MAX_DETAILS: usize = 105;
/// The most `parameters.change` calls of an Apply of more than one group ([`plan::MAX_CHANGES`]
/// inputs each).
pub const MAX_CHANGE_CALLS: usize = 12;
/// The most left-out inputs and features that a scan reply lists one by one; it counts them all.
/// SolidCraft takes no reply over 1 MiB from a plugin.
pub const MAX_SKIPPED: usize = 500;
/// The most parameters one Apply makes (one `parameters.add` each).
pub const MAX_APPLY: usize = 120;

/// The sketches that SolidCraft evaluated, by feature id, each with whether it has a planar
/// constraint, from a `document.inspect` reply with `sketch_counts`; `None` when the reply lists no
/// sketches. The count is no more than a hint: the dimensions of a 3D sketch are not in it.
fn evaluated(doc: &Value) -> Option<HashMap<u64, bool>> {
    let rows = doc.get("sketches")?.as_array()?;
    let constrained = |s: &Value| s.get("constraints").and_then(Value::as_u64) != Some(0);
    Some(
        rows.iter()
            .filter_map(|s| Some((s.get("id")?.as_u64()?, constrained(s))))
            .collect(),
    )
}

/// The calls a scan makes after `document.inspect`: (command, parameters), one per sketch of `doc`
/// that SolidCraft evaluated, then one per extrude, at most [`MAX_DETAILS`]. The sketches are
/// first, those with a planar constraint before the others: a dimension of a sketch that is not
/// read is left out of the scan, while an extrude that is not read only gets a plainer name.
pub fn detail_calls(doc: &Value) -> Vec<(&'static str, Value)> {
    let features = scan::features(doc);
    let evaluated = evaluated(doc);
    let sketches = |constrained: bool| {
        let evaluated = evaluated.as_ref();
        features
            .iter()
            .filter(move |f| {
                let has = evaluated.map_or(Some(true), |e| e.get(&f.id).copied());
                scan::is_sketch(&f.kind) && has == Some(constrained)
            })
            .map(|f| ("sketch.inspect", json!({"sketch": f.id})))
    };
    let extrudes = features
        .iter()
        .filter(|f| !scan::is_sketch(&f.kind) && scan::is_extrude(&f.kind))
        .map(|f| ("timeline.inspect", json!({"feature": f.id})));
    sketches(true)
        .chain(sketches(false))
        .chain(extrudes)
        .take(MAX_DETAILS)
        .collect()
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

/// The most plain-number inputs a scan groups (CamCraftLabs#798): five per feature of a design of
/// [`MAX_FEATURES`], a bound on the plugin's own work. The grouping and the naming grow about
/// linearly (tests/security.rs times 2000 groups of one kind); SolidCraft's own budget of an
/// entry may stop a large scan sooner, with an error and nothing written.
pub const MAX_INPUTS: usize = 10_000;

/// [`scan_replies`] for the entries, which every entry calls before it writes anything: refused,
/// with the reason in the plugin's language, when the design has more than [`MAX_INPUTS`] plain
/// numbers or when the panel's record of its groups would not fit in SolidCraft's user storage
/// (CamCraftLabs#798). `document` is the id of the open design, which the record keeps.
pub fn scan_checked(
    doc: &Value,
    details: &[Value],
    list: &Value,
    document: Option<&str>,
) -> Result<Vec<group::Group>, String> {
    let features = scan::features(doc);
    let dims = scan::sketch_dims(details);
    let ops = scan::operations(details);
    let inputs = scan::inputs(list, &features, &dims, &ops);
    let refused = || text::tf("error.too_large", &[("max", &MAX_INPUTS.to_string())]);
    if inputs.len() > MAX_INPUTS {
        return Err(refused());
    }
    let groups = group::groups(&inputs, &scan::taken_names(list));
    if !state::fits(&groups, document) {
        return Err(refused());
    }
    Ok(groups)
}

/// What the scan of a design leaves out and why, from the same replies as [`scan_replies`].
pub fn skipped_replies(doc: &Value, details: &[Value], list: &Value) -> Vec<skip::Skip> {
    let features = scan::features(doc);
    let names: HashSet<&str> = details
        .iter()
        .filter_map(|d| d.get("name").and_then(Value::as_str))
        .collect();
    let unread: HashSet<&str> = features
        .iter()
        .filter(|f| scan::is_sketch(&f.kind) && !names.contains(f.name.as_str()))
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
