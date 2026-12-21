//! The built-in bindings of the post checks and how a binding is read from JSON. Split from
//! `binding.rs` to keep each file short. Our own format (CamCraftLabs#663).

use crate::{
    Error,
    binding::{Binding, FactRef},
};

include!(concat!(env!("OUT_DIR"), "/rules.rs"));

/// Additive rules only: fragments cannot change a control's modal behaviour.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleFragment {
    control: String,
    rules: Vec<crate::Rule>,
}

fn add_fragments(binding: &mut Binding, fragments: &[(&str, &str)]) -> Result<(), Error> {
    for (name, text) in fragments {
        let fragment: RuleFragment = serde_json::from_str(text)
            .map_err(|e| Error::Binding(format!("rule fragment {name}: {e}")))?;
        if !BUILTIN.contains(&fragment.control.as_str()) {
            return Err(Error::Binding(format!(
                "rule fragment {name}: unknown control {}",
                fragment.control
            )));
        }
        if fragment.rules.is_empty() {
            return Err(Error::Binding(format!("rule fragment {name}: no rules")));
        }
        if fragment.control == binding.control {
            binding.rules.extend(fragment.rules);
        }
    }
    Ok(())
}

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
        let mut b = Self::from_json(text)?;
        if b.control != control {
            return Err(Error::Binding(format!(
                "built-in binding for {control} names control {}",
                b.control
            )));
        }
        add_fragments(&mut b, RULE_FRAGMENTS)?;
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_fragments_are_errors_instead_of_silent_omissions() {
        for text in [
            "{",
            r#"{"control":"typo","rules":[]}"#,
            r#"{"control":"haas-ngc-mill","rules":[]}"#,
            r#"{"control":"haas-ngc-mill","rules":[],"semicolon_ends_block":null}"#,
            r#"{"control":"haas-ngc-mill","rules":[{"check":"typo"}]}"#,
        ] {
            let mut binding = Binding::builtin("linuxcnc").expect("binding");
            let error = add_fragments(&mut binding, &[("broken", text)])
                .expect_err("invalid fragment must be refused");
            assert!(
                error.to_string().contains("rule fragment broken"),
                "{error}"
            );
        }
    }

    #[test]
    fn custom_bindings_do_not_inherit_builtin_fragments() {
        let text = include_str!("../bindings/haas-ngc-mill.json");
        let custom = Binding::from_json(text).expect("custom binding");
        let builtin = Binding::builtin("haas-ngc-mill").expect("built-in binding");
        assert!(builtin.rules.len() > custom.rules.len());
        let custom_report = crate::check("G72", &custom, None).expect("report");
        assert!(
            !custom_report
                .findings
                .iter()
                .any(|f| f.message.starts_with("G72"))
        );
    }
}
