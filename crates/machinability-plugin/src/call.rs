//! Which runs are the call of a program (CamCraftLabs#1631, #1632): a script or an agent that calls an
//! entry with the few fields it needs. Such a run keeps nothing (component/, `quiet`): its answer is the
//! reply, the user's settings and panel stay as they are, and it cannot stop another run. It works with
//! the settings that it gives and the defaults, never with what the user or another run saved, so the
//! same call has the same answer each time. The rule is plugin_panel::call.
//! Provenance: our own code against SolidCraft's plugin dialog (Apache-2.0), v0.77.0.

use crate::options::{dialog_values, is_panel_event};
use crate::{fixmore, intent, jaws, make_it, tapped};
use plugin_panel::call::is_dialog;
use serde_json::{Value, json};

/// The fields that the dialog of each entry always sends (plugin_panel::call::always_sent of its schema).
pub const DIALOGS: [(&str, &[&str]); 5] = [
    (
        "rate",
        &[
            "material",
            "coolant",
            "directions",
            "hardened",
            "prototype",
            "vise_width",
            "language",
            "tool_min_radius",
            "stock",
            "travel",
            "verbose",
        ],
    ),
    ("fix", &["finding", "like", "radius", "shape"]),
    (make_it::ENTRY, &["load", "wet", "slide"]),
    (
        intent::SET_ENTRY,
        &[
            "finish_ra",
            "tool_min_diameter",
            "stock_x",
            "stock_y",
            "stock_z",
            "hardened",
            "square_fit",
        ],
    ),
    (jaws::ENTRY, &["jaws"]),
];

/// Whether the run of `entry` with the parameters `params`, as SolidCraft gave them, is the call of a
/// program. The buttons **Confirm threads** and **Export report** of the ribbon send no field, so only a
/// call with one is a program's.
pub fn of_a_program(entry: &str, params: &Value) -> bool {
    if is_panel_event(params) {
        return false;
    }
    if let Some((_, fields)) = DIALOGS.iter().find(|(e, _)| *e == entry) {
        return !is_dialog(params, fields);
    }
    match entry {
        // No button has it: it needs the number of a finding.
        fixmore::TOOL_ENTRY => true,
        tapped::ENTRY | "report-save" => params.as_object().is_some_and(|m| !m.is_empty()),
        _ => false,
    }
}

/// Puts the settings that a program's call gave in the fix calls of its `reply`, and in those of the
/// `rating` that a fix replies with: the call that fixes a finding must find the same findings, and
/// nothing keeps the settings for it, however many fixes follow each other.
pub fn with_settings(reply: &mut Value, params: &Value) {
    let mut given = dialog_values(params);
    if let Some(o) = given.as_object_mut() {
        // They change no finding.
        o.retain(|k, _| k != "verbose" && k != "language");
    }
    add_to(reply, &given);
    if let Some(rating) = reply.get_mut("rating") {
        add_to(rating, &given);
    }
}

/// Puts the settings `given` in the fix calls of the findings of `rating`.
fn add_to(rating: &mut Value, given: &Value) {
    let calls = rating
        .get_mut("findings")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|f| f.get_mut("fix_calls")?.as_array_mut())
        .flatten();
    for call in calls {
        if let (Some(to), Some(from)) = (
            call.get_mut("params").and_then(Value::as_object_mut),
            given.as_object(),
        ) {
            for (k, v) in from {
                to.entry(k.clone()).or_insert_with(|| json!(v));
            }
        }
    }
}
