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
//! (scan.rs). How it writes: `parameters.add` per new parameter, then one `parameters.change`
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

/// The most features a scan reads (one `sketch.inspect` or `timeline.inspect` call each for
/// sketches and extrudes).
pub const MAX_FEATURES: usize = 2000;

/// The calls a scan makes after `document.inspect`: (command, parameters), one per sketch and
/// per extrude of `features`.
pub fn detail_calls(features: &[scan::Feature]) -> Vec<(&'static str, Value)> {
    features
        .iter()
        .filter_map(|f| {
            if scan::is_sketch(&f.kind) {
                Some(("sketch.inspect", json!({"sketch": f.id})))
            } else if scan::is_extrude(&f.kind) {
                Some(("timeline.inspect", json!({"feature": f.id})))
            } else {
                None
            }
        })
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
    skip::skipped(list, &scan::features(doc), &scan::sketch_dims(details))
}

/// The reply of a scan: the groups as agents read them, and what was left out and why.
pub fn scan_reply(groups: &[group::Group], skipped: &[skip::Skip]) -> Value {
    json!({
        "groups": groups.iter().map(|g| {
            let mut v = g.to_json();
            v["used_by"] = json!(g.owners());
            v
        }).collect::<Vec<_>>(),
        "ticked": groups.iter().filter(|g| g.ticked).count(),
        "inputs": groups.iter().map(|g| g.members.len()).sum::<usize>(),
        "skipped": skipped.iter().map(skip::Skip::to_json).collect::<Vec<_>>(),
        "status": panel::scanned(groups),
    })
}
