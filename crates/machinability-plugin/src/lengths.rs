//! Every length that a plugin sends to SolidCraft names its unit (CamCraftLabs#1669). Our plans are
//! in mm; SolidCraft reads a plain radius, height, length, width, distance or move in the design's
//! own unit, so in an inch design a plain 3 is 76.2 mm. Points (`base`, `corner`, `center`,
//! `origin`, `edges`, `faces`) are mm in every design and stay plain numbers. Both plugins send
//! each command through [`sent`], so a new command cannot forget it.
//! Provenance: our own code against SolidCraft's public source (Apache-2.0): a bare length means
//! the design's units, a point's bare coordinates mm (`crates/engine/src/cmd/features.rs`), and
//! `docs/scripts.md`, "Moving bodies", for `translate`.

use serde_json::Value;

/// The parameters that are one length.
pub const LENGTHS: [&str; 5] = ["distance", "height", "length", "radius", "width"];

/// The parameter that is a list of three lengths (`solid.move`).
pub const MOVE: &str = "translate";

/// `x` mm as SolidCraft takes it in a design of any unit.
pub fn mm(x: f64) -> String {
    format!("{x}mm")
}

/// A plain number as a length in mm; a text has its unit already and stays as it is.
fn name_unit(v: &mut Value) {
    if let Some(x) = v.as_f64() {
        *v = mm(x).into();
    }
}

/// The parameters of `command` with the unit on each length. A command that changes nothing in the
/// design's shape stays as it is: `storage.set` holds a whole document of ours.
pub fn with_units(command: &str, params: &Value) -> Value {
    let mut out = params.clone();
    // Where the command has its lengths; the rest of a timeline command names features.
    let at = match command {
        "timeline.add" => out.get_mut("feature"),
        "timeline.edit" => out.get_mut("set"),
        "timeline.redefine" => out.get_mut("params"),
        c if c.starts_with("solid.") => Some(&mut out),
        _ => None,
    };
    if let Some(fields) = at.and_then(Value::as_object_mut) {
        for key in LENGTHS {
            if let Some(v) = fields.get_mut(key) {
                name_unit(v);
            }
        }
        if let Some(Value::Array(way)) = fields.get_mut(MOVE) {
            way.iter_mut().for_each(name_unit);
        }
    }
    out
}

/// The text of the parameters, as `commands::run` of both plugins sends it.
pub fn sent(command: &str, params: &Value) -> String {
    with_units(command, params).to_string()
}
