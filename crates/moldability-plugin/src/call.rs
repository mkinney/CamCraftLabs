//! Which runs are the call of a program (CamCraftLabs#1631): a script or an agent that calls an entry with
//! the few fields it needs. Such a run keeps nothing (component/, `quiet`): its answer is the reply, the
//! user's settings and panel stay as they are, and it cannot stop another run. The rule is
//! plugin_panel::call; the machinability plugin has the same (its call.rs).
//! Provenance: our own code against SolidCraft's plugin dialog (Apache-2.0), v0.77.0.

use crate::options::is_panel_event;
use plugin_panel::call::is_dialog;
use serde_json::Value;

/// The fields that the dialog of `check` always sends (plugin_panel::call::always_sent of its schema).
pub const DIALOG: [&str; 38] = [
    "process",
    "material",
    "pull",
    "language",
    "parting",
    "machine",
    "gate",
    "measured_ratio",
    "hinge",
    "hardness",
    "texture_depth",
    "silicone",
    "backing",
    "silicone_viscosity",
    "silicone_pot_life",
    "silicone_density",
    "label_weight",
    "label_volume",
    "elongation",
    "modulus",
    "backing_elongation",
    "cast_viscosity",
    "cast_pot_life",
    "cast_density",
    "pressure",
    "vacuum",
    "vacuum_time",
    "room",
    "box_height",
    "box_length",
    "box_width",
    "silicone_over",
    "fill_up",
    "vacuum_in_box",
    "vibration",
    "off_board",
    "all_directions",
    "silicone_filled",
];

/// Whether the run of `entry` with the parameters `params`, as SolidCraft gave them, is the call of a
/// program. The panel has a button for each fix and for **Make mold**, so SolidCraft shows no dialog of
/// theirs, and the button **Export report** of the ribbon sends no field.
pub fn of_a_program(entry: &str, params: &Value) -> bool {
    if is_panel_event(params) {
        return false;
    }
    match entry {
        "check" => !is_dialog(params, &DIALOG),
        "fix-draft" | "fix-corners" | "make-mold" => true,
        "export-report" => params.as_object().is_some_and(|m| !m.is_empty()),
        _ => false,
    }
}
