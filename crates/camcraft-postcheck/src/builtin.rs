//! The built-in bindings of the post checks and how a binding is read from JSON. Split from
//! `binding.rs` to keep each file short. Our own format (CamCraftLabs#663).

use crate::{
    Error,
    binding::{Binding, FactRef},
};

/// The controls with a built-in binding.
pub const BUILTIN: [&str; 4] = [
    "tormach-pathpilot",
    "linuxcnc",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];

impl Binding {
    /// Every fact that the binding cites outside its rules.
    pub fn behaviour_facts(&self) -> impl Iterator<Item = &FactRef> {
        self.tool_change_stops_spindle
            .iter()
            .chain(&self.dwell_takes_x)
            .chain(&self.cycle_follows_plane)
            .chain(&self.length_offset_takes_axes)
            .chain(&self.dynamic_comp)
            .chain(&self.semicolon_ends_block)
            .chain(self.cycle_words_kept.iter().map(|k| &k.fact))
    }

    /// Reads a binding from JSON text.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        serde_json::from_str(text).map_err(|e| Error::Binding(e.to_string()))
    }

    /// The built-in binding of a control (see [`BUILTIN`]).
    pub fn builtin(control: &str) -> Result<Self, Error> {
        let text = match control {
            "tormach-pathpilot" => include_str!("../bindings/tormach-pathpilot.json"),
            "linuxcnc" => include_str!("../bindings/linuxcnc.json"),
            "haas-ngc-mill" => include_str!("../bindings/haas-ngc-mill.json"),
            "fanuc-0if-mc" => include_str!("../bindings/fanuc-0if-mc.json"),
            other => {
                return Err(Error::UnknownControl(format!(
                    "{other} (built in: {})",
                    BUILTIN.join(", ")
                )));
            }
        };
        let b = Self::from_json(text)?;
        if b.control != control {
            return Err(Error::Binding(format!(
                "built-in binding for {control} names control {}",
                b.control
            )));
        }
        Ok(b)
    }
}
